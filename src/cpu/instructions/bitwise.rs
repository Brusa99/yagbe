// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Bitwise Logical Operations
//!
//! AND - Bitwise and
//! XOR - Bitwise exclusive or
//! OR  - Bitwise or
//! CP  - Bitwise compare (compares two values discarding the result)
//! CPL - Bitwise not

use crate::cpu::{Cpu, FetchedData, Flag};

/// Bitwise AND operation
///
/// Sets all the flags.
/// Changes flags and registers.
pub fn and(cpu: &mut Cpu, data: FetchedData) {
    let value = match data {
        FetchedData::Reg8(v) => v,
        FetchedData::Bus8(v) => v,
        _ => unreachable!("Wrong data fed to AND operation"),
    };

    let reg = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 should be an 8bit register in AND operations");
    let result = reg & value;

    cpu.regs.set_flag(Flag::Z, result == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, true);
    cpu.regs.set_flag(Flag::C, false);

    cpu.regs
        .write_u8(&cpu.instr().reg1, result)
        .expect("Reg1 should be an 8bit register in AND operations");
}

/// Bitwise XOR
///
/// Sets all the flags.
/// Changes flags and registers.
pub fn xor(cpu: &mut Cpu, data: FetchedData) {
    let value = match data {
        FetchedData::Reg8(v) => v,
        FetchedData::Bus8(v) => v,
        _ => unreachable!("Wrong data fed to XOR operation"),
    };

    let reg = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 should be an 8bit register in XOR operations");
    let result = reg ^ value;

    cpu.regs.set_flag(Flag::Z, result == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, false);

    cpu.regs
        .write_u8(&cpu.instr().reg1, result)
        .expect("Reg1 should be an 8bit register in XOR operations");
}

/// Bitwise OR
///
/// Sets all the flags.
/// Changes flags and registers.
pub fn or(cpu: &mut Cpu, data: FetchedData) {
    let value = match data {
        FetchedData::Reg8(v) => v,
        FetchedData::Bus8(v) => v,
        _ => unreachable!("Wrong data fed to OR operation"),
    };

    let reg = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 should be an 8bit register in OR operations");
    let result = reg | value;

    cpu.regs.set_flag(Flag::Z, result == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, false);

    cpu.regs
        .write_u8(&cpu.instr().reg1, result)
        .expect("Reg1 should be an 8bit register in OR operations");
}

/// Bitwise compare
///
/// Subtract the value in reg2 from reg1, sets flags based on result.
/// The result is discarded, all flags are set.
/// Changes flags and registers.
pub fn cp(cpu: &mut Cpu, data: FetchedData) {
    let value = match data {
        FetchedData::Reg8(v) => v,
        FetchedData::Bus8(v) => v,
        _ => unreachable!("Wrong data fed to CP operation"),
    };

    let reg = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 should be an 8bit register in CP operations");
    let result = reg.wrapping_sub(value);
    let h = ((reg & 0x0F) as i16 - (value & 0x0F) as i16) < 0;

    cpu.regs.set_flag(Flag::Z, result == 0);
    cpu.regs.set_flag(Flag::N, true);
    cpu.regs.set_flag(Flag::H, h);
    cpu.regs.set_flag(Flag::C, value > reg);
}

/// Complement register (bitwise NOT)
///
/// Sets N and H flags.
pub fn cpl(cpu: &mut Cpu, data: FetchedData) {
    if let FetchedData::Reg8(byte) = data {
        cpu.regs
            .write_u8(&cpu.instr().reg1, !byte)
            .expect("Reg1 should be an 8bit register in CPL operations");
        cpu.regs.set_flag(Flag::N, true);
        cpu.regs.set_flag(Flag::H, true);
    } else {
        unreachable!("Wrong data fed to CPL operation")
    }
}

/// Set or Complement Carry Flag
///
/// Changes N, H and C flags.
pub fn set_cf(cpu: &mut Cpu, complement: bool) {
    let c = match complement {
        true => !cpu.regs.read_flag(Flag::C),
        false => true,
    };
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, false);
    cpu.regs.set_flag(Flag::C, c);
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_and() {
        let filename = "./TEST_AND.gb";
        let op_codes = [
            0xA0, // A <- A AND B
            0xA6, // A <- A AND (HL)
            0xE6, 0x00, // A <- A AND 0x00 (0b0000_000000)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0x25; // 0b0010_0101
        cpu.regs.b = 0x15; // 0b0001_0101
        cpu.regs.write_u16(&RegType::HL, 0xDF00).unwrap();
        bus.write(0xDF00, 0xB6); // 0b1011_0110

        // R8 AND R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xA0);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x15));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0b0000_0101);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // R8 AND (R16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xA6);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xB6));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0b0000_0100);

        // R8 AND N16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE6);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x00));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
    }

    #[test]
    fn test_xor() {
        let filename = "./TEST_XOR.gb";
        let op_codes = [
            0xA8, // A <- A XOR B
            0xAE, // A <- A XOR (HL)
            0xEE, 0x86, // A <- A XOR 0x86 (0b1000_0110)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0x25; // 0b0010_0101
        cpu.regs.b = 0x15; // 0b0001_0101
        cpu.regs.write_u16(&RegType::HL, 0xDF00).unwrap();
        bus.write(0xDF00, 0xB6); // 0b1011_0110

        // R8 XOR R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xA8);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x15));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0b0011_0000);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // R8 XOR (R16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xAE);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xB6));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0b1000_0110);

        // R8 XOR N16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xEE);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x86));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0b0000_0000);
        assert!(cpu.regs.read_flag(Flag::Z));
    }

    #[test]
    fn test_or() {
        let filename = "./TEST_OR.gb";
        let op_codes = [
            0xB0, // A <- A OR B
            0xB6, // A <- A OR (HL)
            0xF6, 0x86, // A <- A OR 0x86 (0b1000_0110)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0x25; // 0b0010_0101
        cpu.regs.b = 0x15; // 0b0001_0101
        cpu.regs.write_u16(&RegType::HL, 0xDF00).unwrap();
        bus.write(0xDF00, 0xB6); // 0b1011_0110

        // R8 OR R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xB0);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x15));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0b0011_0101);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // R8 OR (R16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xB6);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xB6));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0b1011_0111);

        // R8 OR N16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF6);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x86));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0b1011_0111)
    }

    #[test]
    fn test_cp() {
        let filename = "./TEST_CP.gb";
        let op_codes = [
            0xB8, // A <- A CP B
            0xBE, // A <- A CP (HL)
            0xFE, 0x25, // A <- A CP 0x25
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0x25;
        cpu.regs.b = 0x16;
        cpu.regs.write_u16(&RegType::HL, 0xDF00).unwrap();
        bus.write(0xDF00, 0xA4);

        // R8 CP R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xB8);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x16));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(cpu.regs.read_flag(Flag::N));
        assert!(cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // R8 CP (R16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xBE);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xA4));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        // R8 CP N16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xFE);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x25));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_set_cf() {
        let filename = "./TEST_SET_CF.gb";
        let op_codes = [
            0x37, // SCF
            0x3F, // CCF
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x37);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(cpu.regs.read_flag(Flag::C));

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x3F);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }

    #[test]
    fn test_cpl() {
        let filename = "./TEST_CPL.gb";
        let op_codes = [
            0x2F, // CPL
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0b0011_1010;

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x2F);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0b0011_1010));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0b1100_0101);
        assert!(cpu.regs.read_flag(Flag::N));
        assert!(cpu.regs.read_flag(Flag::H));
    }
}
