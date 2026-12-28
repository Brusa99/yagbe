// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Control Flow Operations
//!
//! JP - Jump
//! JR - Relative jump
//! CALL - Function call
//! RET - Function return
//! RETI - Function return with IME flag set
//! PUSH - Stack push
//! POP - Stack pop

use crate::bus::Bus;
use crate::cpu::instructions::conditions::{CondType, check_cond};
use crate::cpu::{Cpu, FetchedData};

/// Copy value to the PC register if conditions are met
///
/// There are 3 subtypes of jump:
/// - Conditional jump
/// - Unconditional jump
/// - HL jump
///
/// The data is read even if the condition is false, increasing the PC.
/// Changes the PC and the SP.
pub fn jp(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    if check_cond(&cpu.instr().cond_type, cpu.regs.f) {
        match data {
            FetchedData::Bus16(val) => {
                cpu.regs.pc = val;
                bus.tick(1); // Taken jump requires one internal cycle
            }
            FetchedData::Reg16(val) => {
                debug_assert_eq!(cpu.op_code, 0xE9);
                cpu.regs.pc = val;
            }
            _ => unreachable!(),
        }
    }
}

/// Relative jump operation
///
/// Adds the value, interpreted as a signed 8-bit integer to the PC if conditions are met.
/// Changes the PC and the SP.
pub fn jr(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    if let FetchedData::Bus8(v) = data {
        if check_cond(&cpu.instr().cond_type, cpu.regs.f) {
            cpu.regs.pc = cpu.regs.pc.wrapping_add(v as i8 as i16 as u16);
            bus.tick(1); // Taken jump requires one internal cycle
        }
    } else {
        unreachable!("Wrong data fed to JR operation");
    }
}

/// CALL operation
///
/// If it matches the condition, pushes the PC to the stack and sets the PC to fetched value.
/// Changes the PC and the SP.
pub fn call(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    if let FetchedData::Bus16(val) = data {
        if check_cond(&cpu.instr().cond_type, cpu.regs.f) {
            bus.tick(1); // Taken jump requires one internal cycle
            let pc_bytes = cpu.regs.pc.to_be_bytes();

            cpu.regs.sp -= 1;
            bus.write(cpu.regs.sp, pc_bytes[0]);
            bus.tick(1);

            cpu.regs.sp -= 1;
            bus.write(cpu.regs.sp, pc_bytes[1]);
            bus.tick(1);

            cpu.regs.pc = val;
        }
    } else {
        unreachable!("Wrong data fed to CALL operation");
    }
}

/// RET operation
///
/// If condition is satisfied, sets the pc from values popped from the stack.
/// Changes the PC and the SP.
pub fn ret(cpu: &mut Cpu, bus: &mut Bus) {
    // Checking for non-trivial condition => 1 internal cycle
    if !matches!(cpu.instr().cond_type, CondType::None) {
        bus.tick(1);
    }
    if check_cond(&cpu.instr().cond_type, cpu.regs.f) {
        let lo = bus.read(cpu.regs.sp);
        cpu.regs.sp += 1;
        bus.tick(1);

        let hi = bus.read(cpu.regs.sp);
        cpu.regs.sp += 1;
        bus.tick(1);

        cpu.regs.pc = u16::from_le_bytes([lo, hi]);
        bus.tick(1);
    }
}

/// RETI operation
///
/// Unconditional return from a function.
/// Enables interrupts by setting IME=1.
/// See RET operation.
pub fn reti(cpu: &mut Cpu, bus: &mut Bus) {
    debug_assert_eq!(cpu.op_code, 0xD9);
    cpu.ime = true;
    ret(cpu, bus);
}

/// RST Operation
///
/// Unconditional function call to the absolute fixed address defined by the opcode.
/// Changes the PC and the SP.
pub fn rst(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    if let FetchedData::Fixed(n) = data {
        let pc_bytes = cpu.regs.pc.to_be_bytes();

        cpu.regs.sp -= 1;
        bus.write(cpu.regs.sp, pc_bytes[0]);
        bus.tick(1);

        cpu.regs.sp -= 1;
        bus.write(cpu.regs.sp, pc_bytes[1]);
        bus.tick(1);

        cpu.regs.pc = u16::from_le_bytes([n, 0x00]);
        bus.tick(1);
    } else {
        unreachable!("Wrong data for RST operation")
    }
}

/// PUSH Operation
///
/// Pushes value fetched from register to the stack.
/// Changes the SP.
pub fn push(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    if let FetchedData::Reg16(val) = data {
        let reg_bytes = val.to_be_bytes();
        bus.tick(1);

        cpu.regs.sp -= 1;
        bus.write(cpu.regs.sp, reg_bytes[0]);
        bus.tick(1);

        cpu.regs.sp -= 1;
        bus.write(cpu.regs.sp, reg_bytes[1]);
        bus.tick(1);
    } else {
        unreachable!("Wrong data fed to PUSH operation")
    }
}

/// POP operation
///
/// Pops two values from the stack and writes them to a 16-bit register.
/// Changes the SP. POP AF sets all flags.
pub fn pop(cpu: &mut Cpu, bus: &mut Bus) {
    let lo = bus.read(cpu.regs.sp);
    cpu.regs.sp += 1;
    bus.tick(1);

    let hi = bus.read(cpu.regs.sp);
    cpu.regs.sp += 1;
    bus.tick(1);

    cpu.regs
        .write_u16(&cpu.instr().reg1, u16::from_le_bytes([lo, hi]))
        .expect("POP OPs should have a 16-bit reg1");
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_jp_unconditional() {
        let filename = "./TEST_JP_UC.gb";
        let op_codes = [
            0xC3, 0x23, 0x01, // unconditional jump to 0x0123
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC3);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0x0123));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0123);
    }

    #[test]
    fn test_jp_conditional() {
        let filename = "./TEST_JP_C.gb";
        let op_codes = [
            0xCA, 0x10, 0x01, // conditional (Z) jump to 0x0110
            0xC2, 0x10, 0x01, // conditional (NZ) jump to 0x0110
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.f = 0;

        // First jump: should not take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCA);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0x0110));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);

        // Second jump: should take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC2);
        assert_eq!(cpu.regs.pc, 0x0104);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0x0110));
        assert_eq!(cpu.regs.pc, 0x0106);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0110);
    }

    #[test]
    fn test_jp_hl() {
        let filename = "./TEST_JP_HL.gb";
        let op_codes = [
            0xE9, 0x10, 0x01, // HL jump + noise
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::HL, 0x4567).unwrap();

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE9);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0x4567));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x4567);
    }

    #[test]
    fn test_jr() {
        let filename = "./TEST_JR.gb";
        let op_codes = [
            0x28, 0x0A, // Conditional (Z) JR by 10
            0x18, 0xFC, // Unconditional JR by -4
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.f = 0x00;

        // First jump: should not take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x28);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);

        // Second jump: should take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x18);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xFC));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0100);
    }

    #[test]
    fn test_call() {
        let filename = "./TEST_CALL.gb";
        let op_codes = [
            0xDC, 0x01, 0x23, // Conditional (C) call
            0xD4, 0x45, 0x56, // Conditional (NC) call
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.f = 0x00;

        // First call: should not take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xDC);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0x2301));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(cpu.regs.sp, 0xFFFE);

        // Second call: should take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xD4);
        assert_eq!(cpu.regs.pc, 0x0104);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0x5645));
        assert_eq!(cpu.regs.pc, 0x0106);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x5645);
        assert_eq!(cpu.regs.sp, 0xFFFC);

        assert_eq!(bus.read(0xFFFD), 0x01);
        assert_eq!(bus.read(0xFFFC), 0x06);
    }

    #[test]
    fn test_ret() {
        let filename = "./TEST_RET.gb";
        let op_codes = [
            0xC8, // Conditional (Z) ret
            0xC9, // Unconditional ret
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.f = 0;
        bus.write(0xFFFD, 0xDD);
        bus.write(0xFFFC, 0xCC);
        cpu.regs.sp -= 2;

        // First call: should not take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC8);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.sp, 0xFFFC);

        // Second call: should take
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC9);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0xDDCC);
        assert_eq!(cpu.regs.sp, 0xFFFE);
    }

    #[test]
    fn test_reti() {
        let filename = "./TEST_RETI.gb";
        let op_codes = [
            0xD9, // Unconditional reti
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        bus.write(0xFFFD, 0xDD);
        bus.write(0xFFFC, 0xCC);
        cpu.regs.sp -= 2;

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xD9);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0xDDCC);
        assert_eq!(cpu.regs.sp, 0xFFFE);
        assert!(cpu.ime);
    }

    #[test]
    fn test_rst() {
        let filename = "./TEST_RST.gb";
        let op_codes = [
            0xDF, // Unconditional rst to 0x18
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xDF);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Fixed(0x18));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0018);
        assert_eq!(cpu.regs.sp, 0xFFFC);

        assert_eq!(bus.read(0xFFFD), 0x01);
        assert_eq!(bus.read(0xFFFC), 0x01);
    }

    #[test]
    fn test_push() {
        let filename = "./TEST_PUSH.gb";
        let op_codes = [
            0xC5, 0xE5, // Push BC, Push HL
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::BC, 0xBBCC).unwrap();
        cpu.regs.write_u16(&RegType::HL, 0x8899).unwrap();

        // First Push
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC5);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0xBBCC));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.sp, 0xFFFC);

        assert_eq!(bus.read(0xFFFD), 0xBB);
        assert_eq!(bus.read(0xFFFC), 0xCC);

        // Second Push
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE5);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0x8899));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.sp, 0xFFFA);

        assert_eq!(bus.read(0xFFFB), 0x88);
        assert_eq!(bus.read(0xFFFA), 0x99);
    }

    #[test]
    fn test_pop() {
        let filename = "./TEST_POP.gb";
        let op_codes = [
            0xF1, // Pop AF
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        bus.write(0xFFFD, 0xAA);
        bus.write(0xFFFC, 0xBB);
        cpu.regs.sp -= 2;

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF1);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None);
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.sp, 0xFFFE);
        assert_eq!(cpu.regs.read_u16(&RegType::AF).unwrap(), 0xAAB0);
    }
}
