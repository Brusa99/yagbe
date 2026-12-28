// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Arithmetic Operations
//!
//! INC  - Increment by 1
//! DEC  - Decrement by 1
//! ADD  - Sum two values
//! ADDS - Sum two values, right value as signed
//! ADDC - Sum two values and the carry flag
//! SUB  - Subtract two values
//! SBC  - Subtract two values and the carry flag
//! DAA  - Decimal Adjust Accumulator

use crate::bus::Bus;
use crate::cpu::{Cpu, FetchedData, Flag};

/// Increment value by 1.
///
/// 8 bit and memory increments set the Z, N and H flags.
/// Changes flags and registers.
pub fn inc(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    // Address mode of the op is determined by the fetched data
    match data {
        FetchedData::Reg16(v) => {
            cpu.regs
                .write_u16(&cpu.instr().reg1, v.wrapping_add(1))
                .expect("INC with AM Reg16 should have a 16-bit reg1");
            bus.tick(1); // 16-bit reg arithmetic requires one internal cycle
        }
        FetchedData::Reg8(v) => {
            let sum = v.wrapping_add(1);
            let z = sum == 0;
            let h = (v & 0x0F) == 0x0F;

            cpu.regs
                .write_u8(&cpu.instr().reg1, sum)
                .expect("INC with AM Reg8 should have a 8-bit reg1");

            cpu.regs.set_flag(Flag::Z, z);
            cpu.regs.set_flag(Flag::N, false);
            cpu.regs.set_flag(Flag::H, h);
        }
        FetchedData::Bus8(v) => {
            debug_assert_eq!(cpu.op_code, 0x34);

            let sum = v.wrapping_add(1);
            let z = sum == 0;
            let h = (v & 0x0F) == 0x0F;

            cpu.regs.set_flag(Flag::Z, z);
            cpu.regs.set_flag(Flag::N, false);
            cpu.regs.set_flag(Flag::H, h);

            // Write to mem
            bus.write(
                cpu.regs
                    .read_u16(&cpu.instr().reg1)
                    .expect("MEM OP should have a 16 bit reg1"),
                sum,
            );
            bus.tick(1);
        }
        _ => unreachable!("INC operations only act on register or on memory"),
    }
}

/// Decrement value by 1.
///
/// 8 bit and memory decrements set the Z, N and H flags.
/// Changes flags and registers.
pub fn dec(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    // Address mode of the op is determined by the fetched data
    match data {
        FetchedData::Reg16(v) => {
            cpu.regs
                .write_u16(&cpu.instr().reg1, v.wrapping_sub(1))
                .expect("DEC with AM Reg16 should have a 16-bit reg1");
            bus.tick(1); // 16-bit reg arithmetic requires one internal cycle
        }
        FetchedData::Reg8(v) => {
            let diff = v.wrapping_sub(1);
            let z = diff == 0;
            let h = (v & 0x0F) == 0; // Half Carry, borrow from bit 4

            cpu.regs
                .write_u8(&cpu.instr().reg1, diff)
                .expect("Dec with AM Reg8 should have a 8-bit reg1");

            cpu.regs.set_flag(Flag::Z, z);
            cpu.regs.set_flag(Flag::N, true);
            cpu.regs.set_flag(Flag::H, h);
        }
        FetchedData::Bus8(v) => {
            debug_assert_eq!(cpu.op_code, 0x35);

            let diff = v.wrapping_sub(1);
            let z = diff == 0;
            let h = (v & 0x0F) == 0; // Half Carry, borrow from bit 4

            cpu.regs.set_flag(Flag::Z, z);
            cpu.regs.set_flag(Flag::N, true);
            cpu.regs.set_flag(Flag::H, h);

            // Write to mem
            bus.write(
                cpu.regs
                    .read_u16(&cpu.instr().reg1)
                    .expect("MEM OP should have a 16 bit reg1"),
                diff,
            );
            bus.tick(1);
        }
        _ => unreachable!("DEC operations only act on register or on memory"),
    }
}

/// Add value to reg1.
///
/// 8 bit additions and signed variant set all flags. 16 bit additions set all flag but Z.
/// Changes flags and registers.
pub fn add(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData, signed: bool) {
    match data {
        FetchedData::Bus8(v) => {
            match signed {
                true => {
                    debug_assert_eq!(cpu.op_code, 0xE8);
                    // This operation requires two extra internal cycles
                    bus.tick(2);

                    let current = cpu
                        .regs
                        .read_u16(&cpu.instr().reg1)
                        .expect("Reg1 should be 16bit in ADD to R16");
                    let sum = current.wrapping_add(v as i8 as i16 as u16);
                    let h = ((current & 0xF) + (v & 0xF) as u16) >= 0x10; // Half Carry
                    let c = ((current & 0xFF) + (v as u16)) > 0xFF; // Full carry

                    cpu.regs.set_flag(Flag::Z, false);
                    cpu.regs.set_flag(Flag::N, false);
                    cpu.regs.set_flag(Flag::H, h);
                    cpu.regs.set_flag(Flag::C, c);

                    cpu.regs
                        .write_u16(&cpu.instr().reg1, sum)
                        .expect("Reg1 should be 16bit in ADD to R16");
                }
                false => {
                    debug_assert!(cpu.op_code == 0x86 || cpu.op_code == 0xC6);

                    let current = cpu
                        .regs
                        .read_u8(&cpu.instr().reg1)
                        .expect("Reg1 should be 8bit in ADD to R8");

                    let sum = current.wrapping_add(v);
                    let h = ((current & 0x0F) + (v & 0x0F)) >= 0x10; // Half Carry
                    let c = (current as u16 + v as u16) > 0xFF; // Full carry

                    cpu.regs.set_flag(Flag::Z, sum == 0);
                    cpu.regs.set_flag(Flag::N, false);
                    cpu.regs.set_flag(Flag::H, h);
                    cpu.regs.set_flag(Flag::C, c);

                    cpu.regs
                        .write_u8(&cpu.instr().reg1, sum)
                        .expect("Reg1 should be 8bit in ADD to R8");
                }
            }
        }
        FetchedData::Reg8(v) => {
            let current = cpu
                .regs
                .read_u8(&cpu.instr().reg1)
                .expect("Reg1 should be 8bit in ADD to R8");

            let sum = current.wrapping_add(v);
            let h = ((current & 0x0F) + (v & 0x0F)) >= 0x10; // Half Carry
            let c = (current as u16 + v as u16) > 0xFF; // Full carry

            cpu.regs.set_flag(Flag::Z, sum == 0);
            cpu.regs.set_flag(Flag::N, false);
            cpu.regs.set_flag(Flag::H, h);
            cpu.regs.set_flag(Flag::C, c);

            cpu.regs
                .write_u8(&cpu.instr().reg1, sum)
                .expect("Reg1 should be 8bit in ADD to R8");
        }
        FetchedData::Reg16(v) => {
            let current = cpu
                .regs
                .read_u16(&cpu.instr().reg1)
                .expect("Reg1 should be 16bit in ADD to R16");

            let sum = current.wrapping_add(v);
            let h = ((current & 0x0FFF) + (v & 0x0FFF)) >= 0x1000; // Half Carry
            let c = (current as u32 + v as u32) > 0xFFFF; // Full carry

            cpu.regs.set_flag(Flag::N, false);
            cpu.regs.set_flag(Flag::H, h);
            cpu.regs.set_flag(Flag::C, c);

            cpu.regs
                .write_u16(&cpu.instr().reg1, sum)
                .expect("Reg1 should be 16bit in ADD to R16");
            bus.tick(1); // 16-bit reg arithmetic requires one internal cycle
        }
        _ => unreachable!("Wrong data fed to ADD operation"),
    }
}

/// Add value and carry flag to reg1
///
/// Sets all flags,
/// Changes flags and registers.
pub fn addc(cpu: &mut Cpu, data: FetchedData) {
    let v = match data {
        FetchedData::Bus8(v) => v,
        FetchedData::Reg8(v) => v,
        _ => unreachable!("Wrong data fed to ADD operation"),
    };
    let current = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 in ADDC OP should be 8-bit");
    let carry_flag = cpu.regs.read_flag(Flag::C) as u8;

    let sum = current.wrapping_add(v).wrapping_add(carry_flag);
    let h = ((current & 0x0F) + (v & 0x0F) + carry_flag) >= 0x10; // Half Carry
    let c = (current as u16 + v as u16 + carry_flag as u16) > 0xFF; // Full carry

    cpu.regs.set_flag(Flag::Z, sum == 0);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, h);
    cpu.regs.set_flag(Flag::C, c);

    cpu.regs
        .write_u8(&cpu.instr().reg1, sum)
        .expect("Reg1 in ADDC OP should be 8-bit");
}

/// Subtract value flag to reg1.
///
/// Optionally subtracts carry flag
/// Sets all flags.
/// Changes flags and registers.
pub fn sub(cpu: &mut Cpu, data: FetchedData, carry: bool) {
    let v = match data {
        FetchedData::Bus8(v) => v,
        FetchedData::Reg8(v) => v,
        _ => unreachable!("Wrong data fed to SUB or SBC operation"),
    };
    let current = cpu
        .regs
        .read_u8(&cpu.instr().reg1)
        .expect("Reg1 in SUB OP should be 8-bit");

    let carry_flag = if carry {
        cpu.regs.read_flag(Flag::C) as u8
    } else {
        0
    };

    let diff = current.wrapping_sub(v).wrapping_sub(carry_flag);
    let h = ((current & 0x0F) as i16 - (v & 0x0F) as i16 - carry_flag as i16) < 0;
    let c = (current as i16 - v as i16 - carry_flag as i16) < 0;

    cpu.regs.set_flag(Flag::Z, diff == 0);
    cpu.regs.set_flag(Flag::N, true);
    cpu.regs.set_flag(Flag::H, h);
    cpu.regs.set_flag(Flag::C, c);

    cpu.regs
        .write_u8(&cpu.instr().reg1, diff)
        .expect("Reg1 in SUB OP should be 8-bit");
}

/// Decimal Adjust Accumulator
///
/// Designed to be used after performing an arithmetic instruction whose inputs were in Binary-Coded
/// Decimal (BCD), adjusting the result to likewise be in BCD.
/// Changes the registers and the Z, H and C flags.
pub fn daa(cpu: &mut Cpu, data: FetchedData) {
    if let FetchedData::Reg8(reg) = data {
        let mut adj = 0;
        let n = cpu.regs.read_flag(Flag::N);
        let h = cpu.regs.read_flag(Flag::H);
        let c = cpu.regs.read_flag(Flag::C);

        if h || (!n && (reg & 0x0F) > 0x09) {
            adj += 0x06;
        }
        if c || (!n && (reg > 0x99)) {
            adj += 0x60;
            cpu.regs.set_flag(Flag::C, true);
        }
        let reg_new = match n {
            true => reg.wrapping_sub(adj),
            false => reg.wrapping_add(adj),
        };

        cpu.regs.set_flag(Flag::Z, reg_new == 0);
        cpu.regs.set_flag(Flag::H, false);

        cpu.regs
            .write_u8(&cpu.instr().reg1, reg_new)
            .expect("Reg1 in DAA OP should be 8-bit");
    } else {
        unreachable!("Wrong data fed to ADD operation")
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_inc() {
        let filename = "./TEST_INC.gb";
        let op_codes = [
            0x13, // Increase DE
            0x24, // Increase H
            0x34, // Increase (HL)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.h = 0xCC;
        cpu.regs.l = 0x00;
        cpu.regs.d = 0x00;
        cpu.regs.e = 0x00;
        bus.write(0xCD00, 0xFF);

        // Increase R16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x13);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0x00));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.read_u16(&RegType::DE).unwrap(), 0x01);

        // Increase R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x24);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0xCC));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.h, 0xCD);

        // Increase (HL)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x34);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xFF));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(bus.read(0xCD00), 0x00);
        assert!(cpu.regs.read_flag(Flag::Z));
        assert!(!cpu.regs.read_flag(Flag::N));
    }

    #[test]
    fn test_dec() {
        let filename = "./TEST_DEC.gb";
        let op_codes = [
            0x1B, // Decrease DE
            0x25, // Decrease H
            0x35, // Decrease (HL)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.d = 0x05;
        cpu.regs.e = 0x00;
        cpu.regs.h = 0xD0;
        cpu.regs.l = 0x00;
        bus.write(0xCF00, 0x01);

        // Decrease R16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x1B);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0x0500));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.read_u16(&RegType::DE).unwrap(), 0x04FF);

        // Decrease R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x25);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0xD0));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.h, 0xCF);
        assert!(cpu.regs.read_flag(Flag::H));

        // Decrease (HL)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x35);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x01));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(bus.read(0xCF00), 0x00);
        assert!(cpu.regs.read_flag(Flag::Z));
    }

    #[test]
    fn test_add() {
        let filename = "./TEST_ADD.gb";
        let op_codes = [
            0x09, // Add BC to HL
            0x81, // Add C to A
            0xC6, 0x08, // Add 8 to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0x05;
        cpu.regs.b = 0x10;
        cpu.regs.h = 0xD0;
        cpu.regs.l = 0x00;

        // Add R16 to R16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x09);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0x1005));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xE005);

        // Add R8 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x81);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x05));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0x06); // reg A start as 0x01

        // Add n8 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xC6);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x08));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0x0E);
    }

    #[test]
    fn test_adds() {
        let filename = "./TEST_ADDS.gb";
        let op_codes = [
            0xE8, 0xD2, // Add -46 to SP
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE8);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xD2));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.sp, 0xFFD0);
    }

    #[test]
    fn test_addc() {
        let filename = "./TEST_ADDC.gb";
        let op_codes = [
            0x8D, // Add L to A
            0x8E, // Add (HL) to A
            0xCE, 0x0A, // Add 10 to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0xA0;
        cpu.regs.l = 0x01;
        cpu.regs.h = 0xD0;
        bus.write(0xD001, 0x1E);
        cpu.regs.set_flag(Flag::C, true);

        // Add R8 to R8, with carry flag set to 1
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x8D);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x01));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0xA2);

        // Add (R16) to R8, with carry flag set to 0
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x8E);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x1E));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0xC0);
        assert!(cpu.regs.read_flag(Flag::H));

        // Add N8 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xCE);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0xCA);
    }

    #[test]
    fn test_sub() {
        let filename = "./TEST_SUB.gb";
        let op_codes = [
            0x95, // Subtract L to A
            0x96, // Subtract (HL) to A
            0xD6, 0x10, // Subtract 10 to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0xA0;
        cpu.regs.l = 0x01;
        cpu.regs.h = 0xD0;
        bus.write(0xD001, 0x8F);

        // Sub R8 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x95);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x01));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0x9F);

        // Sub (R16) to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x96);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x8F));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0x10);

        // Sub N16 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xD6);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x10));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0x00);
        assert!(cpu.regs.read_flag(Flag::Z));
    }

    #[test]
    fn test_sbc() {
        let filename = "./TEST_SBC.gb";
        let op_codes = [
            0x9D, // Subtract L to A
            0x9E, // Subtract (HL) to A
            0xDE, 0x0A, // Subtract 10 to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0x01;
        cpu.regs.f = 0x00;
        cpu.regs.l = 0x02;
        cpu.regs.h = 0xD0;
        bus.write(0xD002, 0x8F);

        // Sub R8 to R8, carry flag as false
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x9D);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x02));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0xFF);
        assert!(cpu.regs.read_flag(Flag::C));

        // Sub (R16) to R8, with carry flag
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x9E);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x8F));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0x6F);

        // Sub N16 to R8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xDE);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.a, 0x65);
    }

    #[test]
    fn test_daa() {
        let filename = "./TEST_DAA.gb";
        let op_codes = [0x27, 0x27];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.a = 0xAB;
        cpu.regs.set_flag(Flag::H, true);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x27);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0xAB));

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0x11);
        assert!(cpu.regs.read_flag(Flag::C));
        assert!(!cpu.regs.read_flag(Flag::H));

        cpu.regs.set_flag(Flag::N, true);
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x27);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x11));

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.a, 0xB1);
        assert!(cpu.regs.read_flag(Flag::C)); // unaffected
        assert!(!cpu.regs.read_flag(Flag::H));
    }
}
