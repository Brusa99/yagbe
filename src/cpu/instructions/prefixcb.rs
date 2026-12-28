// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use crate::bus::Bus;
use crate::cpu::{Cpu, FetchedData, Flag, RegType};

enum CBOp {
    Rlc,
    Rrc,
    Rl,
    Rr,
    Sla,
    Sra,
    Swap,
    Srl,
    Bit(u8),
    Res(u8),
    Set(u8),
}

fn decode_reg(byte: u8) -> RegType {
    let low = byte & 0x0F;
    match low {
        0x0 | 0x8 => RegType::B,
        0x1 | 0x9 => RegType::C,
        0x2 | 0xA => RegType::D,
        0x3 | 0xB => RegType::E,
        0x4 | 0xC => RegType::H,
        0x5 | 0xD => RegType::L,
        0x6 | 0xE => RegType::HL,
        0x7 | 0xF => RegType::A,
        _ => unreachable!("Low byte can be from 0 to F"),
    }
}

fn decode_op(byte: u8) -> CBOp {
    match byte {
        0x00..=0x07 => CBOp::Rlc,
        0x08..=0x0F => CBOp::Rrc,
        0x10..=0x17 => CBOp::Rl,
        0x18..=0x1F => CBOp::Rr,
        0x20..=0x27 => CBOp::Sla,
        0x28..=0x2F => CBOp::Sra,
        0x30..=0x37 => CBOp::Swap,
        0x38..=0x3F => CBOp::Srl,
        0x40..=0x47 => CBOp::Bit(0),
        0x48..=0x4F => CBOp::Bit(1),
        0x50..=0x57 => CBOp::Bit(2),
        0x58..=0x5F => CBOp::Bit(3),
        0x60..=0x67 => CBOp::Bit(4),
        0x68..=0x6F => CBOp::Bit(5),
        0x70..=0x77 => CBOp::Bit(6),
        0x78..=0x7F => CBOp::Bit(7),
        0x80..=0x87 => CBOp::Res(0),
        0x88..=0x8F => CBOp::Res(1),
        0x90..=0x97 => CBOp::Res(2),
        0x98..=0x9F => CBOp::Res(3),
        0xA0..=0xA7 => CBOp::Res(4),
        0xA8..=0xAF => CBOp::Res(5),
        0xB0..=0xB7 => CBOp::Res(6),
        0xB8..=0xBF => CBOp::Res(7),
        0xC0..=0xC7 => CBOp::Set(0),
        0xC8..=0xCF => CBOp::Set(1),
        0xD0..=0xD7 => CBOp::Set(2),
        0xD8..=0xDF => CBOp::Set(3),
        0xE0..=0xE7 => CBOp::Set(4),
        0xE8..=0xEF => CBOp::Set(5),
        0xF0..=0xF7 => CBOp::Set(6),
        0xF8..=0xFF => CBOp::Set(7),
    }
}

pub fn prefix_cb(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    // Decode op
    let op_byte = match data {
        FetchedData::Bus8(v) => v,
        _ => unreachable!("PrefixCB operation byte must be prefetched from the bus"),
    };
    let op = decode_op(op_byte);
    let reg = decode_reg(op_byte);

    // Get input byte
    let in_byte = match reg {
        RegType::HL => {
            let byte = bus.read(
                cpu.regs
                    .read_u16(&reg)
                    .expect("Prefix CB should only access memory pointed to by HL"),
            );
            bus.tick(1);
            byte
        }
        _ => cpu
            .regs
            .read_u8(&reg)
            .expect("Only 8-bit registers and HL are valid register fo CB, HL already covered"),
    };

    // Process byte, set flags
    let res_byte = match op {
        CBOp::Rlc => rlc(cpu, in_byte),
        CBOp::Rrc => rrc(cpu, in_byte),
        CBOp::Rl => rl(cpu, in_byte),
        CBOp::Rr => rr(cpu, in_byte),
        CBOp::Sla => sla(cpu, in_byte),
        CBOp::Sra => sra(cpu, in_byte),
        CBOp::Swap => swap(cpu, in_byte),
        CBOp::Srl => srl(cpu, in_byte),
        CBOp::Bit(b) => bit(cpu, in_byte, b),
        CBOp::Res(b) => res(in_byte, b),
        CBOp::Set(b) => set(in_byte, b),
    };

    // Write byte and ret cycles
    match reg {
        RegType::HL => {
            bus.write(
                cpu.regs
                    .read_u16(&reg)
                    .expect("Prefix CB should only access memory pointed to by HL"),
                res_byte,
            );
            if !matches!(op, CBOp::Bit(_)) {
                // Bit operation only uses one bus access on hardware (?)
                bus.tick(1);
            }
        }
        _ => {
            cpu.regs
                .write_u8(&reg, res_byte)
                .expect("Only 8-bit registers and HL are valid register fo CB, HL already covered");
        }
    }
}

/// Rotate the byte left, store leftmost in carry flag.
/// Sets all flags.
fn rlc(cpu: &mut Cpu, byte: u8) -> u8 {
    let c = (byte & 0b1000_0000) == 0b1000_0000;

    cpu.regs.set_flag(Flag::Z, byte == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);

    byte.rotate_left(1)
}

/// Rotate the byte right, store rightmost in carry flag.
/// Sets all flags.
fn rrc(cpu: &mut Cpu, byte: u8) -> u8 {
    let c = (byte & 0b0000_0001) == 0b0000_0001;

    cpu.regs.set_flag(Flag::Z, byte == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);

    byte.rotate_right(1)
}

/// Rotate the byte left, using the carry flag as extra byte.
/// Sets all flags.
fn rl(cpu: &mut Cpu, byte: u8) -> u8 {
    let c_old = cpu.regs.read_flag(Flag::C);
    let c_new = (byte & 0b1000_0000) == 0b1000_0000;
    let res = (byte << 1) + (c_old as u8);

    cpu.regs.set_flag(Flag::Z, res == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c_new);

    res
}

/// Rotate the byte right, using the carry flag as extra byte.
/// Sets all flags.
fn rr(cpu: &mut Cpu, byte: u8) -> u8 {
    let c_old = cpu.regs.read_flag(Flag::C);
    let c_new = (byte & 0b0000_0001) == 0b0000_0001;
    let res = (byte >> 1) + ((c_old as u8) << 7); // (byte >> 1) + 0bC000_0000

    cpu.regs.set_flag(Flag::Z, res == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c_new);

    res
}

/// Shift the byte left arithmetically. Leftmost byte gets transferred to carry flag.
/// Sets all flags.
fn sla(cpu: &mut Cpu, byte: u8) -> u8 {
    let c = (byte & 0b1000_0000) == 0b1000_0000;
    let res = byte << 1;

    cpu.regs.set_flag(Flag::Z, res == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);

    res
}

/// Shift the byte right arithmetically. Rightmost byte gets transferred to carry flag.
/// Leftmost bit (bit 7) is unchanged.
/// Sets all flags.
fn sra(cpu: &mut Cpu, byte: u8) -> u8 {
    let c = (byte & 0b0000_0001) == 0b0000_0001;
    let bit7 = byte & 0b1000_0000;
    let res = (byte >> 1) + bit7;

    cpu.regs.set_flag(Flag::Z, res == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);

    res
}

/// Swap the lower 4 bits with the upper ones.
/// Sets all flags.
fn swap(cpu: &mut Cpu, byte: u8) -> u8 {
    cpu.regs.set_flag(Flag::Z, byte == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, false);

    byte.rotate_left(4)
}

/// Shift the byte right logically. Rightmost byte gets transferred to carry flag.
/// Sets all flags.
fn srl(cpu: &mut Cpu, byte: u8) -> u8 {
    let c = (byte & 0b0000_0001) == 0b0000_0001;
    let res = byte >> 1;

    cpu.regs.set_flag(Flag::Z, res == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);

    res
}

/// Test bit in byte, set the Z flag if bit not set.
/// Sets flags Z, N and H.
fn bit(cpu: &mut Cpu, byte: u8, bit: u8) -> u8 {
    let not_z = (byte & (1 << bit)) == (1 << bit);

    cpu.regs.set_flag(Flag::Z, !not_z);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, true);

    // This operation does not modify the bit and could avoid returning it
    // To keep consistency with other operations though it is easier to return it.
    byte
}

/// Set the selected bit in byte to 0.
fn res(byte: u8, bit: u8) -> u8 {
    byte & !(1 << bit)
}

/// Set the selected bit in byte to 1.
fn set(byte: u8, bit: u8) -> u8 {
    byte | (1 << bit)
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_rlc() {
        let filename = "./TEST_RLC.gb";
        let op_codes = [
            0xCB, 0x01, // RLC C
            0xCB, 0x05, // RLC L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1011_0110;
        cpu.regs.l = 0b0000_0000;

        // RLC C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x01));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0110_1101);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // RLC L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x05));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_rrc() {
        let filename = "./TEST_RRC.gb";
        let op_codes = [
            0xCB, 0x09, // RRC C
            0xCB, 0x0D, // RRC L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1010_0111;
        cpu.regs.l = 0b0000_0000;

        // RRC C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x09));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b1101_0011);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // RRC L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x0D));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_rl() {
        let filename = "./TEST_RL.gb";
        let op_codes = [
            0xCB, 0x11, // RL C
            0xCB, 0x15, // RL L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.f = 0;
        cpu.regs.c = 0b1011_0110;
        cpu.regs.b = 0;
        cpu.regs.h = 0;
        cpu.regs.l = 0b0000_0000;

        // RL C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x11));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0110_1100);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // RL L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x15));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0001);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_rc() {
        let filename = "./TEST_RR.gb";
        let op_codes = [
            0xCB, 0x19, // RR C
            0xCB, 0x1D, // RR L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1010_0111;
        cpu.regs.l = 0b0000_0000;
        cpu.regs.b = 0;
        cpu.regs.h = 0;
        cpu.regs.f = 0;

        // RR C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x19));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0101_0011);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // RR L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x1D));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b1000_0000);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_sla() {
        let filename = "./TEST_SLA.gb";
        let op_codes = [
            0xCB, 0x21, // SLA C
            0xCB, 0x25, // SLA L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1011_0110;
        cpu.regs.l = 0b0000_0000;

        // SLA C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x21));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0110_1100);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // SLA L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x25));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_sra() {
        let filename = "./TEST_SRA.gb";
        let op_codes = [
            0xCB, 0x29, // SRA C
            0xCB, 0x2D, // SRA L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1010_0111;
        cpu.regs.l = 0b0000_0000;

        // SRA C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x29));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b1101_0011);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // SRA L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x2D));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_swap() {
        let filename = "./TEST_SWAP.gb";
        let op_codes = [
            0xCB, 0x31, // SWAP C
            0xCB, 0x35, // SWAP L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1011_0110;
        cpu.regs.l = 0b0000_0000;

        // SWAP C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x31));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0110_1011);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // SWAP L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x35));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_srl() {
        let filename = "./TEST_SRL.gb";
        let op_codes = [
            0xCB, 0x39, // SRL C
            0xCB, 0x3D, // SRL L
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0b1010_0111;
        cpu.regs.l = 0b0000_0000;

        // SRL C
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x39));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.c, 0b0101_0011);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // SRL L
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x3D));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.l, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_bit() {
        let filename = "./TEST_BIT.gb";
        let op_codes = [
            0xCB, 0x54, // BIT 2 of H
            0xCB, 0x7B, // BIT 7 of E
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.h = 0b1010_0111;
        cpu.regs.e = 0b0011_0100;

        // BIT 2 of H
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x54));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.h, 0b1010_0111); // unchanged
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(cpu.regs.read_flag(Flag::H));

        // BIT 7 of E
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x7B));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.e, 0b0011_0100); // unchanged
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(cpu.regs.read_flag(Flag::H));
    }

    #[test]
    fn test_res() {
        let filename = "./TEST_RES.gb";
        let op_codes = [
            0xCB, 0x94, // RES 2 of H
            0xCB, 0xBB, // RES 7 of E
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.h = 0b1010_0111;
        cpu.regs.e = 0b0011_0100;

        // RES 2 of H
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x94));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.h, 0b1010_0011);

        // RES 7 of E
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xBB));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.e, 0b0011_0100);
    }

    #[test]
    fn test_set() {
        let filename = "./TEST_SET.gb";
        let op_codes = [
            0xCB, 0xD4, // SET 2 of H
            0xCB, 0xFB, // SET 7 of E
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.h = 0b1010_0111;
        cpu.regs.e = 0b0011_0100;

        // SET 2 of H
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xD4));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.h, 0b1010_0111);

        // SET 7 of E
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCB);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xFB));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.e, 0b1011_0100);
    }
}
