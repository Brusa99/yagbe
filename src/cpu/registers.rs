// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::Flag;

#[derive(Debug)]
#[allow(unused)]
pub enum RegType {
    None,
    A,
    F, // Not a valid register
    B,
    C,
    D,
    E,
    H,
    L,
    AF,
    BC,
    DE,
    HL,
    SP,
    PC,
}

#[derive(Serialize, Deserialize)]
pub struct Registers {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16, // Stack Pointer
    pub pc: u16, // Program Counter
}

impl Registers {
    pub fn new() -> Registers {
        Registers {
            a: 0x01,
            f: 0xB0,
            b: 0x00,
            c: 0x13,
            d: 0x00,
            e: 0xD8,
            h: 0x01,
            l: 0x4D,
            sp: 0xFFFE,
            pc: 0x0100,
        }
    }

    // Read data in registers as u8
    pub fn read_u8(&self, reg: &RegType) -> Result<u8, Box<dyn Error>> {
        let data = match reg {
            RegType::A => self.a,
            RegType::F => self.f,
            RegType::B => self.b,
            RegType::C => self.c,
            RegType::D => self.d,
            RegType::E => self.e,
            RegType::H => self.h,
            RegType::L => self.l,
            _ => return Err("Invalid register type".into()),
        };
        Ok(data)
    }

    pub fn write_u8(&mut self, reg: &RegType, val: u8) -> Result<(), Box<dyn Error>> {
        match reg {
            RegType::A => self.a = val,
            RegType::F => self.f = val,
            RegType::B => self.b = val,
            RegType::C => self.c = val,
            RegType::D => self.d = val,
            RegType::E => self.e = val,
            RegType::H => self.h = val,
            RegType::L => self.l = val,
            _ => return Err("Invalid register type".into()),
        };
        Ok(())
    }

    /// Read data in registers as u16
    ///
    /// Example: read_u16(BC) -> [B as u8, C as u8]
    pub fn read_u16(&self, reg: &RegType) -> Result<u16, Box<dyn Error>> {
        let data = match reg {
            // Cast registers to u16
            RegType::A => self.a as u16,
            RegType::F => self.f as u16,
            RegType::B => self.b as u16,
            RegType::C => self.c as u16,
            RegType::D => self.d as u16,
            RegType::E => self.e as u16,
            RegType::H => self.h as u16,
            RegType::L => self.l as u16,

            RegType::AF => u16::from_be_bytes([self.a, self.f]),
            RegType::BC => u16::from_be_bytes([self.b, self.c]),
            RegType::DE => u16::from_be_bytes([self.d, self.e]),
            RegType::HL => u16::from_be_bytes([self.h, self.l]),

            RegType::SP => self.sp,
            RegType::PC => self.pc,

            RegType::None => return Err("Invalid register type".into()),
        };
        Ok(data)
    }

    pub fn write_u16(&mut self, reg: &RegType, val: u16) -> Result<(), Box<dyn Error>> {
        match reg {
            RegType::AF => {
                let bytes = val.to_be_bytes(); // [hi ,lo]
                self.a = bytes[0];
                // F register cannot be set entirely
                let z = bytes[1] & (1 << 7) == (1 << 7);
                let n = bytes[1] & (1 << 6) == (1 << 6);
                let h = bytes[1] & (1 << 5) == (1 << 5);
                let c = bytes[1] & (1 << 4) == (1 << 4);

                self.set_flag(Flag::Z, z);
                self.set_flag(Flag::N, n);
                self.set_flag(Flag::H, h);
                self.set_flag(Flag::C, c);
            }
            RegType::BC => {
                let bytes = val.to_be_bytes(); // [hi ,lo]
                self.b = bytes[0];
                self.c = bytes[1];
            }
            RegType::DE => {
                let bytes = val.to_be_bytes(); // [hi ,lo]
                self.d = bytes[0];
                self.e = bytes[1];
            }
            RegType::HL => {
                let bytes = val.to_be_bytes(); // [hi ,lo]
                self.h = bytes[0];
                self.l = bytes[1];
            }

            RegType::SP => self.sp = val,
            RegType::PC => self.pc = val,

            _ => return Err("Invalid register type".into()),
        };
        Ok(())
    }

    /// Set a flag of the F register to boolean val.
    pub fn set_flag(&mut self, flag: Flag, val: bool) {
        // Find bit to modify
        let mask = match flag {
            Flag::Z => 1 << 7,
            Flag::N => 1 << 6,
            Flag::H => 1 << 5,
            Flag::C => 1 << 4,
        };

        if val {
            self.f |= mask; // set the bit
        } else {
            self.f &= !mask; // clear the bit
        }
    }

    /// Read a flag og the F register
    pub fn read_flag(&self, flag: Flag) -> bool {
        match flag {
            Flag::Z => (self.f & 0b1000_0000) != 0,
            Flag::N => (self.f & 0b0100_0000) != 0,
            Flag::H => (self.f & 0b0010_0000) != 0,
            Flag::C => (self.f & 0b0001_0000) != 0,
        }
    }
}

impl fmt::Display for Registers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "A:{:02X} F:{:02X} B:{:02X} C:{:02X} D:{:02X} E:{:02X} H:{:02X} L:{:02X}",
            self.a, self.f, self.b, self.c, self.d, self.e, self.h, self.l
        )?;
        write!(f, " SP:{:04X} PC:{:04X}", self.sp, self.pc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_returns_correct_u16() {
        let regs = Registers {
            a: 0x13,
            f: 0xA6,
            b: 0x17,
            c: 0x9B,
            d: 0xB1,
            e: 0x7E,
            h: 0xA1,
            l: 0x09,
            sp: 0x1000,
            pc: 0x0100,
        };

        assert_eq!(regs.read_u16(&RegType::C).unwrap(), 0x009B);
        assert_eq!(regs.read_u16(&RegType::D).unwrap(), 0x00B1);
        assert_eq!(regs.read_u16(&RegType::PC).unwrap(), 0x0100);
        assert_eq!(regs.read_u16(&RegType::BC).unwrap(), 0x179B);
        assert_eq!(regs.read_u16(&RegType::HL).unwrap(), 0xA109);
    }

    #[test]
    fn correct_flag_bit_is_set() {
        let mut reg = Registers::new();

        reg.f = 0b0000_0000;
        assert_eq!(reg.f, 0b0000_0000);
        reg.set_flag(Flag::Z, true);
        assert_eq!(reg.f, 0b1000_0000);
        reg.set_flag(Flag::N, true);
        assert_eq!(reg.f, 0b1100_0000);
        reg.set_flag(Flag::H, true);
        assert_eq!(reg.f, 0b1110_0000);
        reg.set_flag(Flag::C, true);
        assert_eq!(reg.f, 0b1111_0000);

        reg.f = 0b1111_0000;
        assert_eq!(reg.f, 0b1111_0000);
        reg.set_flag(Flag::Z, false);
        assert_eq!(reg.f, 0b0111_0000);
        reg.set_flag(Flag::N, false);
        assert_eq!(reg.f, 0b0011_0000);
        reg.set_flag(Flag::H, false);
        assert_eq!(reg.f, 0b0001_0000);
        reg.set_flag(Flag::C, false);
        assert_eq!(reg.f, 0b0000_0000);
    }
}
