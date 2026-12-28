// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Miscellaneous Operations
//!
//! NOP - No Operation
//! DI - Disable interrupts
//! RLCA, RRCA, RLC, RRC - Rotations

use crate::bus::Bus;
use crate::cpu::{Cpu, FetchedData, Flag};

/// No Operation.
pub fn nop() {}

/// Disable Interrupts by clearing the IME flag.
pub fn di(cpu: &mut Cpu) {
    cpu.ime = false;
}

pub fn ei(cpu: &mut Cpu) {
    cpu.ime_to_schedule = true;
}

pub fn stop(cpu: &mut Cpu, bus: &mut Bus) {
    // Reset (timer) divider register.
    bus.write(0xFF04, 0x00);
    bus.tick(1);

    eprintln!("Stopping");
    cpu.stopped = true;
}

pub fn halt(cpu: &mut Cpu) {
    cpu.halted = true;
}

/// Rotate byte. (RLCA, RRCA, RLC, RRC)
///
/// If param right is true, rotates right, else rotates left.
/// If param include_c_flag is true, uses the C flag as an extra bit.
/// Changes the registers and flags.
pub fn rotate(cpu: &mut Cpu, data: FetchedData, right: bool, include_c_flag: bool) {
    if let FetchedData::Reg8(byte) = data {
        // Rotate the byte
        let c_new = match right {
            false => (byte & 0b1000_0000) == 0b1000_0000,
            true => (byte & 0b0000_0001) == 0b0000_0001,
        };
        let c_old = cpu.regs.read_flag(Flag::C);
        let rotated = match (right, include_c_flag) {
            (false, false) => byte.rotate_left(1),
            (true, false) => byte.rotate_right(1),
            (false, true) => (byte << 1) + (c_old as u8),
            (true, true) => (byte >> 1) + ((c_old as u8) << 7),
        };

        // Set flags
        cpu.regs.set_flag(Flag::Z, false);
        cpu.regs.set_flag(Flag::N, false);
        cpu.regs.set_flag(Flag::H, false);
        cpu.regs.set_flag(Flag::C, c_new);

        // Write byte
        cpu.regs
            .write_u8(&cpu.instr().reg1, rotated)
            .expect("Rotate operation should have a 8-bir reg1");
    } else {
        unreachable!("Wrong data fed to rotate operation.")
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_nop() {
        let filename = "./TEST_NOP.gb";
        let op_codes = [0x00; 10];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x00);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);

        cpu.exec(&mut bus, data);
    }

    #[test]
    fn test_di() {
        let filename = "./TEST_DI.gb";
        let op_codes = [0xF3; 10];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF3);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);

        cpu.exec(&mut bus, data);
        assert!(!cpu.ime);
    }

    #[test]
    fn test_ei() {
        let filename = "./TEST_EI.gb";
        let op_codes = [0xFB];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.ime = false;

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xFB);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);

        cpu.exec(&mut bus, data);
        assert!(!cpu.ime);

        cpu.ei_delay();
        assert!(!cpu.ime);

        // another operation
        cpu.ei_delay();
        assert!(cpu.ime);
    }

    #[test]
    fn test_halt() {
        let filename = "./TEST_HALT.gb";
        let op_codes = [0x76];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.ime = false;

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x76);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);

        cpu.exec(&mut bus, data);
        assert!(cpu.halted);
    }

    #[test]
    fn test_rotate() {
        let filename = "./TEST_ROTATE.gb";
        let op_codes = [
            0x07, // RLCA
            0x0F, // RRCA
            0x17, // RLA
            0x1F, // RRA
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0b0011_0110;

        // RLCA
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x07);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0b0011_0110));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0b0110_1100);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // RRCA
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x0F);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0b0110_1100));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0b0011_0110);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // RLA
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x17);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0b0011_0110));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0b0110_1100);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));

        // RRA
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x1F);
        assert_eq!(cpu.regs.pc, 0x0104);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0b0110_1100));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0b0011_0110);
        assert!(!cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
        assert!(!cpu.regs.read_flag(Flag::H));
        assert!(!cpu.regs.read_flag(Flag::C));
    }
}
