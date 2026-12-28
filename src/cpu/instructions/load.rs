// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Load operations
//!
//! LD load
//! LDI load increment
//! LDD load decrement
//! LDH load high

use crate::bus::Bus;
use crate::cpu::{AddressMode, Cpu, FetchedData, Flag};

/// Load operation
///
/// Loads fetched data from register/immediate/memory to register/memory
/// Can change registers and PC.
pub fn ld(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    match cpu.instr().address_mode {
        AddressMode::Imm8ToReg8 | AddressMode::Reg8ToReg8 => ld8_direct(cpu, data),
        AddressMode::Imm16ToReg16 | AddressMode::Reg16ToReg16 => ld16_direct(cpu, bus, data),
        AddressMode::MemToReg8 => ld_from_mem(cpu, data),
        AddressMode::Reg8ToMem | AddressMode::Reg16ToMem | AddressMode::ImmToMem => {
            ld_to_mem(cpu, bus, data)
        }
        AddressMode::AdjRegToReg => ld_adj(cpu, bus, data),
        _ => unreachable!("Invalid Address Mode in load operation"),
    }
}

/// Load fetched data to 8-bit register.
fn ld8_direct(cpu: &mut Cpu, data: FetchedData) {
    let value = match data {
        FetchedData::Bus8(v) => v,
        FetchedData::Reg8(v) => v,
        _ => unreachable!("Wrong data provided to 8-bit load operation"),
    };

    cpu.regs
        .write_u8(&cpu.instr().reg1, value)
        .expect("LD to 8-bit register should have an 8-bit register as reg1");
}

/// Load fetched data to a 16-bit register
fn ld16_direct(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    let value = match data {
        FetchedData::Bus16(v) => v,
        FetchedData::Reg16(v) => {
            debug_assert_eq!(cpu.op_code, 0xF9, "Only r16 to r16 load is op 0xF9");
            bus.tick(1);
            v
        }
        _ => unreachable!("Wrong data provided to 16-bit load operation"),
    };

    cpu.regs
        .write_u16(&cpu.instr().reg1, value)
        .expect("LD to 16-bit register should have non null reg1");
}

/// Load to an 8 bit register from data fetched from memory
fn ld_from_mem(cpu: &mut Cpu, data: FetchedData) {
    if let FetchedData::Bus8(d) = data {
        cpu.regs
            .write_u8(&cpu.instr().reg1, d)
            .expect("Reg1 of a LD op that writes value fetched from memory should be 8-bit");
    } else {
        unreachable!("Fetched data must come from memory");
    };
}

/// Load data to a memory address.
///
/// The cpu doesn't access memory directly but through the bus, so this function returns a
/// BusRequest with the address pointed to by the instruction reg1 register and the value provided.
///
/// There are 5 possible memory writes for the ld operation:
/// (r16),r8 | FetchedData = value | multiple
/// (r16),n8 | FetchedData = value | 0x36
/// (n16),SP | FetchedData = addr  | 0x08
/// (n16),A  | FetchedData = addr  | 0xEA
/// (C),A    | FetchedData = value | 0xE3
///
///
/// Note: all other load operation only load the data arg **to** somewhere, i.e. the fetched data is
///     the thing being loaded. But operations 0x08, 0xE0 (LDH) and 0xEA load from reg to memory
///     pointed by imm.
fn ld_to_mem(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    match data {
        FetchedData::Reg8(a) => {
            // Get address, if reg1 is null than write to addr pointed by imm value
            let addr = match cpu.regs.read_u16(&cpu.instr().reg1) {
                Ok(val) => val,
                Err(_) => {
                    debug_assert_eq!(cpu.op_code, 0xEA);
                    let lo = bus.read(cpu.regs.pc);
                    cpu.regs.pc += 1;
                    bus.tick(1);

                    let hi = bus.read(cpu.regs.pc);
                    cpu.regs.pc += 1;
                    bus.tick(1);

                    u16::from_le_bytes([lo, hi])
                }
            };
            bus.write(addr, a);
            bus.tick(1);
        }
        FetchedData::Reg16(aa) => {
            debug_assert_eq!(cpu.op_code, 0x08);
            // write two times (16 bit) to the address pointed by pc
            let reg_bytes = aa.to_le_bytes(); // This is just SP

            let lo = bus.read(cpu.regs.pc);
            cpu.regs.pc += 1;
            bus.tick(1);

            let hi = bus.read(cpu.regs.pc);
            cpu.regs.pc += 1;
            bus.tick(1);

            let addr = u16::from_le_bytes([lo, hi]);

            bus.write(addr, reg_bytes[0]);
            bus.tick(1);

            bus.write(addr + 1, reg_bytes[1]);
            bus.tick(1);
        }
        FetchedData::Bus8(d) => {
            debug_assert_eq!(cpu.op_code, 0x36);
            bus.write(
                cpu.regs
                    .read_u16(&cpu.instr().reg1)
                    .expect("Write to mem OP should not have a null reg1"),
                d,
            );
            bus.tick(1);
        }
        _ => unreachable!(),
    }
}

/// Load to the reg1 register, 16-bit data calculated by adding fetched data as signed 8-bit operand
/// to the 16-bit value of the reg2 register.
///
/// Sets the flags:
/// flags.Z = 0
/// flags.N = 0
/// flags.H = 1 if carry_per_bit[3] else 0
/// flags.C = 1 if carry_per_bit[7] else 0
fn ld_adj(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    debug_assert_eq!(cpu.op_code, 0xF8);
    // This operation requires an extra internal cycle
    bus.tick(1);

    // Fetch operands
    let e = match data {
        FetchedData::Bus8(u) => u as i8,
        _ => unreachable!("Adjusted register load can only adjust with 8 bit immediate values"),
    };
    let base_reg_val = cpu
        .regs
        .read_u16(&cpu.instr().reg2)
        .expect("Register value to manipulate cannot be None");

    // Compute
    let res = base_reg_val.wrapping_add(e as u16);
    let h = ((base_reg_val & 0xF) + ((e as u16) & 0xF)) > 0xF; // Half carry (bit 3)
    let c = ((base_reg_val & 0xFF) + ((e as u16) & 0xFF)) > 0xFF; // Full carry (bit 7)

    // Set register and Flags
    cpu.regs
        .write_u16(&cpu.instr().reg1, res)
        .expect("reg1 in AdjRegToReg cannot be None");
    cpu.regs.set_flag(Flag::Z, false);
    cpu.regs.set_flag(Flag::N, false);
    cpu.regs.set_flag(Flag::H, h);
    cpu.regs.set_flag(Flag::C, c);
}

/// Load with increment
///
/// Like LD but increments the register used as memory address after using it.
/// Changes the registers.
pub fn ldi(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    let reg_to_incr = match cpu.instr().address_mode {
        AddressMode::Reg8ToMem => {
            debug_assert_eq!(cpu.op_code, 0x22);
            ld_to_mem(cpu, bus, data);
            &cpu.instr().reg1
        }
        AddressMode::MemToReg8 => {
            debug_assert_eq!(cpu.op_code, 0x2A);
            ld_from_mem(cpu, data);
            &cpu.instr().reg2
        }
        _ => unreachable!(),
    };

    // Increment (This could be `cpu.reg.hl += 1` but we generalize)
    cpu.regs
        .write_u16(
            reg_to_incr,
            cpu.regs.read_u16(reg_to_incr).unwrap().wrapping_add(1),
        )
        .expect("LDI OP: register to increment should be 16-bit");
}

/// Load with decrement
///
/// Like LD but decrements the register used as memory address after using it.
/// Changes the registers.
pub fn ldd(cpu: &mut Cpu, bus: &mut Bus, data: FetchedData) {
    let reg_to_decr = match cpu.instr().address_mode {
        AddressMode::Reg8ToMem => {
            debug_assert_eq!(cpu.op_code, 0x32);
            ld_to_mem(cpu, bus, data);
            &cpu.instr().reg1
        }
        AddressMode::MemToReg8 => {
            debug_assert_eq!(cpu.op_code, 0x3A);
            ld_from_mem(cpu, data);
            &cpu.instr().reg2
        }
        _ => unreachable!(),
    };

    // Decrement (This could be `cpu.reg.hl -= 1` but we generalize)
    cpu.regs
        .write_u16(
            reg_to_decr,
            cpu.regs.read_u16(reg_to_decr).unwrap().wrapping_sub(1),
        )
        .expect("LDI OP: register to increment should be 16-bit");
}

/// LDH operation
///
/// The only difference with the rest of the LDs is that if used manipulated
/// 8-bit values for memory addresses. These 8 bits are summed to 0xFF00 to
/// obtain a full 16-bit address.
pub fn ldh(cpu: &mut Cpu, bus: &mut Bus) {
    // 0xE0 LDH (a8),A => read n from bus at PC; write reg2 to FF+n; (3)
    // 0xE2 LDH (C),A  => write reg2 to FF+reg1
    // 0xF0 LDH A,(a8) => read n from bus at PC; set reg1 to value at FF+n (3)
    // 0xF2 LDH A,(C)  => set reg1 to FF+reg2

    // We do not generalize here since it would require a new Address Mode
    match cpu.op_code {
        0xE0 => {
            let n = bus.read(cpu.regs.pc);
            cpu.regs.pc += 1;
            bus.tick(1);

            let addr = u16::from_be_bytes([0xFF, n]);
            let value = cpu.regs.read_u8(&cpu.instr().reg2).unwrap();

            bus.write(addr, value);
            bus.tick(1);
        }
        0xE2 => {
            let value = cpu.regs.read_u8(&cpu.instr().reg2).unwrap();

            let lsb = cpu.regs.read_u8(&cpu.instr().reg1).unwrap();
            let addr = u16::from_be_bytes([0xFF, lsb]);

            bus.write(addr, value);
            bus.tick(1);
        }
        0xF0 => {
            let n = bus.read(cpu.regs.pc);
            cpu.regs.pc += 1;
            bus.tick(1);

            let addr = u16::from_be_bytes([0xFF, n]);
            let value = bus.read(addr);
            bus.tick(1);

            cpu.regs.write_u8(&cpu.instr().reg1, value).unwrap();
        }
        0xF2 => {
            let lsb = cpu.regs.read_u8(&cpu.instr().reg2).unwrap();

            let addr = u16::from_be_bytes([0xFF, lsb]);
            let value = bus.read(addr);
            bus.tick(1);

            cpu.regs.write_u8(&cpu.instr().reg1, value).unwrap();
        }
        _ => unreachable!("Unexpected OP code in LDH OP"),
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::test_utils;
    use crate::cpu::*;

    #[test]
    fn test_ld8_direct() {
        let filename = "./TEST_LD8_DIR.gb";
        let op_codes = [
            0x06, 0x23, // Load 0x23 to B
            0x78, // Load B to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        // Load immediate
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x06);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x23));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.b, 0x23);

        // Load from register
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x78);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x23));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(cpu.regs.a, 0x23);
    }

    #[test]
    fn test_ld16_direct() {
        let filename = "./TEST_LD16_DIR.gb";
        let op_codes = [
            0x21, 0xCD, 0xAB, // Load 0x23 to B
            0xF9, // Load HL to SP
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        // Load immediate
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x21);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus16(0xABCD));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xABCD);

        // Load from register
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF9);
        assert_eq!(cpu.regs.pc, 0x0104);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0xABCD));
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0104);
        assert_eq!(cpu.regs.sp, 0xABCD);
    }

    #[test]
    fn test_ld_from_mem() {
        let filename = "./TEST_LD_FORM_MEM.gb";
        let op_codes = [
            0x0A, // Load (BC) to A
            0x46, // Load (HL) to B
            0xFA, 0x50, 0xC0, // Load (n16) to A
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::BC, 0xC050).unwrap();
        cpu.regs.write_u16(&RegType::HL, 0xC160).unwrap();
        bus.write(0xC050, 0x99);
        bus.write(0xC160, 0xCC);

        // Load to A from R16
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x0A);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x99));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(cpu.regs.a, 0x99);

        // Load to R8 from (HL)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x46);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xCC));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.b, 0xCC);

        // Load to A from (n16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xFA);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x99));
        assert_eq!(cpu.regs.pc, 0x0105);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0105);
        assert_eq!(cpu.regs.a, 0x99);
    }

    #[test]
    fn test_ld_to_mem() {
        let filename = "./TEST_LD_TO_MEM.gb";
        let op_codes = [
            0x12, // Load A to (DE)
            0x70, // Load B to (HL)
            0xEA, 0x10, 0xC0, // Load A to n(16)
            0x08, 0x50, 0xC1, // Load SP to (n16)
            0x36, 0x66, // Load n8 to (HL)
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::DE, 0xC150).unwrap();
        cpu.regs.write_u16(&RegType::HL, 0xC010).unwrap();
        cpu.regs.a = 0x0A;
        cpu.regs.b = 0x0B;

        // Load A to (R16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x12);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(bus.read(0xC150), 0x0A);

        // Load R8 to (HL)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x70);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x0B));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(bus.read(0xC010), 0x0B);

        // Load A to (n16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xEA);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0105);
        assert_eq!(bus.read(0xC010), 0x0A);

        // Load SP to (n16)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x08);
        assert_eq!(cpu.regs.pc, 0x0106);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg16(0xFFFE));
        assert_eq!(cpu.regs.pc, 0x0106);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0108);
        assert_eq!(bus.read(0xC150), 0xFE);
        assert_eq!(bus.read(0xC151), 0xFF);

        // Load n8 to (HL)
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x36);
        assert_eq!(cpu.regs.pc, 0x0109);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0x66));
        assert_eq!(cpu.regs.pc, 0x010A);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x010A);
        assert_eq!(bus.read(0xC010), 0x66);
    }

    #[test]
    fn test_ld_adj() {
        let filename = "./TEST_LD_ADJ.gb";
        let op_codes = [
            0xF8, 0xD2, // Load SP-46 to HL
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);

        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF8);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xD2));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xFFD0);
    }

    #[test]
    fn test_ldi() {
        let filename = "./TEST_LDI.gb";
        let op_codes = [
            0x22, // Load A to (HL), increment HL
            0x2A, // Load (HL) into A, increment HL
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::HL, 0xDDEE).unwrap();
        bus.write(0xDDEF, 0xAA);
        cpu.regs.a = 0x0A;

        // Load into mem
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x22);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(bus.read(0xDDEE), 0x0A);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xDDEF);

        // Load from mem
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x2A);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xAA));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0xAA);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xDDF0);
    }

    #[test]
    fn test_ldd() {
        let filename = "./TEST_LDD.gb";
        let op_codes = [
            0x32, // Load A to (HL), decrement HL
            0x3A, // Load (HL) into A, decrement HL
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.write_u16(&RegType::HL, 0xDDEE).unwrap();
        bus.write(0xDDED, 0xAA);
        cpu.regs.a = 0x0A;

        // Load into mem
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x32);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Reg8(0x0A));
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0101);
        assert_eq!(bus.read(0xDDEE), 0x0A);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xDDED);

        // Load from mem
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0x3A);
        assert_eq!(cpu.regs.pc, 0x0102);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::Bus8(0xAA));
        assert_eq!(cpu.regs.pc, 0x0102);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0xAA);
        assert_eq!(cpu.regs.read_u16(&RegType::HL).unwrap(), 0xDDEC);
    }

    #[test]
    fn test_ldh() {
        let filename = "./TEST_LDH.gb";
        let op_codes = [
            0xF0, 0x90, // Load 0xFF+n8 to A
            0xF2, // Load 0xFF+C to A
            0xE0, 0x91, // Load A to 0xFF+n8
            0xE2, // Load A to 0xFF+C
        ];
        let (mut cpu, mut bus) = test_utils::setup(filename, &op_codes);
        cpu.regs.c = 0x9C;
        bus.write(0xFF90, 0xAA);
        bus.write(0xFF9C, 0xCC);

        // Load 0xFF+n8 to A
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF0);
        assert_eq!(cpu.regs.pc, 0x0101);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None); // LDH is implied
        assert_eq!(cpu.regs.pc, 0x0101);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0102);
        assert_eq!(cpu.regs.a, 0xAA);

        // Load 0xFF+C to A
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xF2);
        assert_eq!(cpu.regs.pc, 0x0103);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None); // LDH is implied
        assert_eq!(cpu.regs.pc, 0x0103);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0103);
        assert_eq!(cpu.regs.a, 0xCC);

        // Load A to 0xFF+n8
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE0);
        assert_eq!(cpu.regs.pc, 0x0104);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None); // LDH is implied
        assert_eq!(cpu.regs.pc, 0x0104);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0105);
        assert_eq!(bus.read(0xFF91), 0xCC);
        assert_eq!(cpu.regs.a, 0xCC);

        // Load A to 0xFF+C
        cpu.regs.a = 0x21;
        cpu.read_op(&mut bus);
        assert_eq!(cpu.op_code, 0xE2);
        assert_eq!(cpu.regs.pc, 0x0106);

        let data = cpu.fetch_data(&mut bus);
        assert_eq!(data, FetchedData::None); // LDH is implied
        assert_eq!(cpu.regs.pc, 0x0106);

        cpu.exec(&mut bus, data);
        assert_eq!(cpu.regs.pc, 0x0106);
        assert_eq!(bus.read(0xFF9C), 0x21);
    }
}
