// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! An instruction is made up of
//! Instruction type: jump, increment, ...
//! Address mode: the type of operand of the instruction, like an 8-bit
//!     register, no operand, copy to, ...
//! 2 Register types: Cpu register can be interpreted as 16bit or 8bit. Can be
//!     None if the address mode doesn't require it.
//! Condition Type: What flags (F register) should be set or not set for the
//!     instruction.

pub mod conditions;
mod table;

use super::RegType;
use conditions::CondType;
pub use table::INSTRUCTIONS;

// Operations
mod arithmetic;
mod bitwise;
mod control_flow;
mod load;
mod misc;
mod prefixcb;

pub use arithmetic::{add, addc, daa, dec, inc, sub};
pub use bitwise::{and, cp, cpl, or, set_cf, xor};
pub use control_flow::{call, jp, jr, pop, push, ret, reti, rst};
pub use load::{ld, ldd, ldh, ldi};
pub use misc::{di, ei, halt, nop, rotate, stop};
pub use prefixcb::prefix_cb;

#[derive(Debug)]
pub enum InstrType {
    Invalid, // OP codes that do not translate to an instruction
    Ld,
    Ldi, // Load increment
    Ldd, // Load decrement
    Ldh, // Load high (loads from 8bit instead of 16bit by adding 0xFF00)
    Nop,
    Inc,
    Dec,
    Add,
    Adds, // Add signed
    Addc, // Add carry
    Sub,
    Sbc, // Sub carry
    Daa,
    And,
    Or,
    Xor,
    Cp,
    Cpl,
    Ccf,
    Scf,
    Jp,
    Jr,
    Call,
    Ret,
    Reti,
    Rst,
    Pop,
    Push,
    Rlca,
    Rrca,
    Rla,
    Rra,
    Di,
    Ei,
    Stop,
    Halt,
    PrefixCB,
}

#[derive(Debug)]
pub enum AddressMode {
    Implied,      // No operand
    Reg8,         // r8
    Reg16,        // r16
    Imm8,         // n8
    Imm16,        // n16
    Mem,          // Operations that only affect memory
    Reg8ToReg8,   // r8,r8
    Imm8ToReg8,   // r8,n8
    Reg16ToReg16, // r16,r16
    Imm16ToReg16, // r16,n16
    MemToReg8,    // This is for any op `LD r8,(r16)` or `LD r8,(n16)`
    Reg8ToMem,    // x16,r8
    Reg16ToMem,   // x16,r16
    ImmToMem,     // Imm is always 8 bit; only ops 0x36 `LD (HL),d8` and 0xF0 `LDH A, (a8)`
    AdjRegToReg,  // Register adjusted with a signed 8 bit operand to register (0xF8: LD HL,SP+r8)
    Fixed(u8),    // Hard coded opcode value for RST
}

#[derive(Debug)]
pub struct Instruction {
    pub i_type: InstrType,
    pub address_mode: AddressMode,
    pub reg1: RegType,
    pub reg2: RegType,
    pub cond_type: CondType,
}
