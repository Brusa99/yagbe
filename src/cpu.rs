// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

mod instructions;
mod registers;

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::bus::Bus;

pub use instructions::conditions::Flag;
use instructions::{AddressMode, INSTRUCTIONS, InstrType, Instruction};
use instructions::{
    add, addc, and, call, cp, cpl, daa, dec, di, ei, halt, inc, jp, jr, ld, ldd, ldh, ldi, nop, or,
    pop, prefix_cb, push, ret, reti, rotate, rst, set_cf, stop, sub, xor,
};
use registers::{RegType, Registers};

#[derive(Serialize, Deserialize)]
pub struct Cpu {
    pub regs: Registers,
    op_code: u8,
    pub halted: bool,
    pub stopped: bool,
    pub ime: bool, // IME Flag
    pub ime_scheduled: bool,
    pub ime_to_schedule: bool,
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu {
            regs: Registers::new(),
            op_code: 0x00,
            halted: false,
            stopped: false,
            ime: true, // Interrupt Master Enable
            ime_scheduled: false,
            ime_to_schedule: false,
        }
    }

    /// Read the next instruction from the bus.
    ///
    /// Increases the PC by 1.
    pub fn read_op(&mut self, bus: &mut Bus) {
        self.op_code = bus.read(self.regs.pc);
        self.regs.pc += 1;
        bus.tick(1);
    }

    fn instr(&self) -> &'static Instruction {
        &INSTRUCTIONS[self.op_code as usize]
    }

    /// Fetch data needed for the operation
    pub fn fetch_data(&mut self, bus: &mut Bus) -> FetchedData {
        match self.instr().address_mode {
            // Read at PC
            AddressMode::Imm8
            | AddressMode::Imm8ToReg8
            | AddressMode::ImmToMem
            | AddressMode::AdjRegToReg => {
                let data = bus.read(self.regs.pc);
                self.regs.pc += 1;
                bus.tick(1);

                FetchedData::Bus8(data)
            }
            AddressMode::Imm16 | AddressMode::Imm16ToReg16 => {
                let lo = bus.read(self.regs.pc);
                self.regs.pc += 1;
                bus.tick(1);

                let hi = bus.read(self.regs.pc);
                self.regs.pc += 1;
                bus.tick(1);

                FetchedData::Bus16(u16::from_le_bytes([lo, hi]))
            }

            // Read from memory
            AddressMode::Mem => {
                let addr = self
                    .regs
                    .read_u16(&self.instr().reg1)
                    .expect("OP with AM::Mem shouldn't have a None reg1");
                let data = bus.read(addr);
                bus.tick(1);

                FetchedData::Bus8(data)
            }
            AddressMode::MemToReg8 => {
                let addr = match self.regs.read_u16(&self.instr().reg2) {
                    Ok(a) => a,
                    Err(_) => {
                        // reg2 was null => LD r8,(n16)
                        debug_assert_eq!(self.op_code, 0xFA);

                        let lo = bus.read(self.regs.pc);
                        self.regs.pc += 1;
                        bus.tick(1);

                        let hi = bus.read(self.regs.pc);
                        self.regs.pc += 1;
                        bus.tick(1);

                        u16::from_le_bytes([lo, hi])
                    }
                };
                let data = bus.read(addr);
                bus.tick(1);
                FetchedData::Bus8(data)
            }

            // Read from registers
            AddressMode::Reg8 => {
                let data = self
                    .regs
                    .read_u8(&self.instr().reg1)
                    .expect("Reg8 OPs should have an R8 as reg1");

                FetchedData::Reg8(data)
            }
            AddressMode::Reg8ToReg8 => {
                let data = self
                    .regs
                    .read_u8(&self.instr().reg2)
                    .expect("Reg8ToReg8 OPs should have an R8 as reg2");

                FetchedData::Reg8(data)
            }
            AddressMode::Reg16 => {
                #[cfg(debug_assertions)]
                {
                    // Check that reg1 is an R16 and not an R8
                    match self.instr().reg1 {
                        RegType::AF
                        | RegType::BC
                        | RegType::DE
                        | RegType::HL
                        | RegType::SP
                        | RegType::PC => {}
                        _ => panic!(
                            "Instruction {:?} has address type {:?} and reg1 is {:?}",
                            self.op_code,
                            self.instr().address_mode,
                            self.instr().reg1
                        ),
                    }
                }

                let data = self
                    .regs
                    .read_u16(&self.instr().reg1)
                    .expect("Reg16 OPs should have a non null reg1");

                FetchedData::Reg16(data)
            }
            AddressMode::Reg16ToReg16 => {
                let data = self
                    .regs
                    .read_u16(&self.instr().reg2)
                    .expect("Reg16ToReg16 OPs should have a non null reg2");

                FetchedData::Reg16(data)
            }
            AddressMode::Reg8ToMem => {
                let data = self
                    .regs
                    .read_u8(&self.instr().reg2)
                    .expect("Reg8ToMem OPs should read from a R8 reg2");

                FetchedData::Reg8(data)
            }
            AddressMode::Reg16ToMem => {
                let data = self
                    .regs
                    .read_u16(&self.instr().reg2)
                    .expect("Reg16ToMem OPs should read from a not null reg2");

                FetchedData::Reg16(data)
            }

            // Read fixed or null values
            AddressMode::Fixed(v) => FetchedData::Fixed(v),
            AddressMode::Implied => FetchedData::None,
        }
    }

    /// Set IME to true if scheduled
    pub fn ei_delay(&mut self) {
        if self.ime_scheduled {
            self.ime_scheduled = false;
            self.ime = true;
        }
        if self.ime_to_schedule {
            self.ime_to_schedule = false;
            self.ime_scheduled = true;
        }
    }

    /// Execute current instruction.
    pub fn exec(&mut self, bus: &mut Bus, data: FetchedData) {
        match self.instr().i_type {
            InstrType::Invalid => panic!("Invalid instruction"),

            // Misc
            InstrType::Nop => nop(),
            InstrType::Di => di(self),
            InstrType::Ei => ei(self),
            InstrType::Halt => halt(self),
            InstrType::Stop => stop(self, bus),
            InstrType::Rlca => rotate(self, data, false, false),
            InstrType::Rrca => rotate(self, data, true, false),
            InstrType::Rla => rotate(self, data, false, true),
            InstrType::Rra => rotate(self, data, true, true),

            // Control Flow
            InstrType::Jp => jp(self, bus, data),
            InstrType::Jr => jr(self, bus, data),
            InstrType::Call => call(self, bus, data),
            InstrType::Ret => ret(self, bus),
            InstrType::Reti => reti(self, bus),
            InstrType::Rst => rst(self, bus, data),
            InstrType::Push => push(self, bus, data),
            InstrType::Pop => pop(self, bus),

            // Load
            InstrType::Ld => ld(self, bus, data),
            InstrType::Ldi => ldi(self, bus, data),
            InstrType::Ldd => ldd(self, bus, data),
            InstrType::Ldh => ldh(self, bus),

            // Arithmetic
            InstrType::Inc => inc(self, bus, data),
            InstrType::Dec => dec(self, bus, data),
            InstrType::Add => add(self, bus, data, false),
            InstrType::Adds => add(self, bus, data, true),
            InstrType::Addc => addc(self, data),
            InstrType::Sub => sub(self, data, false),
            InstrType::Sbc => sub(self, data, true),
            InstrType::Daa => daa(self, data),

            // Bitwise Logic
            InstrType::And => and(self, data),
            InstrType::Xor => xor(self, data),
            InstrType::Or => or(self, data),
            InstrType::Cp => cp(self, data),
            InstrType::Cpl => cpl(self, data),
            InstrType::Scf => set_cf(self, false),
            InstrType::Ccf => set_cf(self, true),

            InstrType::PrefixCB => prefix_cb(self, bus, data),
        }
    }

    /// Check if the cpu has pending interrupt requests
    pub fn has_pending_interrupts(&self, bus: &Bus) -> bool {
        // Interrupt check does not require any cycles
        let ie_byte = bus.read(0xFFFF); // IE: Allowed interrupts
        let if_byte = bus.read(0xFF0F); // IF: Requested interrupts
        ie_byte & if_byte != 0
    }

    fn handle_interrupt(
        &mut self,
        bus: &mut Bus,
        interrupt_type: InterruptType,
        ie_byte: u8,
        if_byte: u8,
    ) -> bool {
        let (bit, address) = match interrupt_type {
            InterruptType::VBlank => (0, 0x0040),
            InterruptType::LCDStat => (1, 0x0048),
            InterruptType::Timer => (2, 0x0050),
            InterruptType::Serial => (3, 0x0058),
            InterruptType::Joypad => (4, 0x0060),
        };

        if (ie_byte & if_byte) & (1 << bit) == (1 << bit) {
            bus.write(0xFF0F, if_byte & !(1 << bit));
            bus.tick(1);
            self.regs.pc = address;
            return true;
        }
        false
    }

    /// Pause the current program and jump to interrupt vector.
    pub fn service_interrupt(&mut self, bus: &mut Bus) {
        // Reset IME flag
        self.ime = false;

        // Internal ticks
        bus.tick(2);

        // Pause current program: push PC to stack
        let pc_bytes = self.regs.pc.to_be_bytes();
        self.regs.sp -= 1;
        bus.write(self.regs.sp, pc_bytes[0]);
        bus.tick(1);

        self.regs.sp -= 1;
        bus.write(self.regs.sp, pc_bytes[1]);
        bus.tick(1);

        // Jump to vector and clear bit
        let ie_byte = bus.read(0xFFFF); // IE: Allowed interrupts
        let if_byte = bus.read(0xFF0F); // IF: Requested interrupts

        use InterruptType as it;
        for i in [it::VBlank, it::LCDStat, it::Timer, it::Serial, it::Joypad] {
            if self.handle_interrupt(bus, i, ie_byte, if_byte) {
                return; // Only handle one interrupt at a time
            }
        }
        unreachable!("Interrupt request existence should have been checked previously");
    }
}

enum InterruptType {
    VBlank,
    LCDStat,
    Timer,
    Serial,
    Joypad,
}

#[derive(PartialEq)]
pub enum FetchedData {
    None,
    Bus8(u8),
    Bus16(u16),
    Reg8(u8),
    Reg16(u16),
    Fixed(u8),
}

impl fmt::Debug for FetchedData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchedData::None => write!(f, "None"),
            FetchedData::Bus8(v) => write!(f, "Bus8  0x{:02X}", v),
            FetchedData::Bus16(v) => write!(f, "Bus16 0x{:04X}", v),
            FetchedData::Reg8(v) => write!(f, "Reg8  0x{:02X}", v),
            FetchedData::Reg16(v) => write!(f, "Reg16 0x{:04X}", v),
            FetchedData::Fixed(v) => write!(f, "Fixed 0x{:02X}", v),
        }
    }
}

#[cfg(test)]
mod test_utils {
    use super::*;

    use crate::bus::Bus;
    use crate::cart::Cartridge;
    use crate::cart::test_utils::TestRom;

    /// Create a cpu with a fake rom with parametric op codes.
    pub fn setup(filename: &str, op_codes: &[u8]) -> (Cpu, Bus) {
        let rom = TestRom::from_op_codes(filename, op_codes);

        let cart = Cartridge::load(&rom.path).unwrap();

        let bus = Bus::new(cart);
        (Cpu::new(), bus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization() {
        let mut cpu = Cpu::new();
        cpu.regs.a = 0x8;
        cpu.op_code = 0xBA;
        cpu.ime = false;

        let serialized = rmp_serde::to_vec(&cpu).unwrap();
        let deserialized: Cpu = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(cpu.regs.a, deserialized.regs.a);
        assert_eq!(cpu.op_code, deserialized.op_code);
        assert_eq!(cpu.ime, deserialized.ime);
    }
}
