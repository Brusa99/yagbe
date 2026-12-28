// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Table of instructions
//!
//! Ref: https://www.pastraiser.com/cpu/gameboy/gameboy_opcodes.html

use super::{AddressMode, CondType, InstrType, Instruction, RegType};

const INVALID_INSTR: Instruction = Instruction {
    i_type: InstrType::Invalid,
    address_mode: AddressMode::Implied,
    reg1: RegType::None,
    reg2: RegType::None,
    cond_type: CondType::None,
};

pub const INSTRUCTIONS: [Instruction; 256] = {
    let mut table = [INVALID_INSTR; 256];

    table[0x00] = Instruction {
        i_type: InstrType::Nop,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x01] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm16ToReg16,
        reg1: RegType::BC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x02] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::BC,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x03] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg16,
        reg1: RegType::BC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x04] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::B,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x05] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::B,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x06] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::B,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x07] = Instruction {
        i_type: InstrType::Rlca,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x08] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg16ToMem,
        reg1: RegType::None,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0x09] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg16ToReg16,
        reg1: RegType::HL,
        reg2: RegType::BC,
        cond_type: CondType::None,
    };
    table[0x0A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::BC,
        cond_type: CondType::None,
    };
    table[0x0B] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg16,
        reg1: RegType::BC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x0C] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::C,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x0D] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::C,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x0E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::C,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x0F] = Instruction {
        i_type: InstrType::Rrca,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x10] = Instruction {
        i_type: InstrType::Stop,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x11] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm16ToReg16,
        reg1: RegType::DE,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x12] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::DE,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x13] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg16,
        reg1: RegType::DE,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x14] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::D,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x15] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::D,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x16] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::D,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x17] = Instruction {
        i_type: InstrType::Rla,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x18] = Instruction {
        i_type: InstrType::Jr,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x19] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg16ToReg16,
        reg1: RegType::HL,
        reg2: RegType::DE,
        cond_type: CondType::None,
    };
    table[0x1A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::DE,
        cond_type: CondType::None,
    };
    table[0x1B] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg16,
        reg1: RegType::DE,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x1C] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::E,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x1D] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::E,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x1E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::E,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x1F] = Instruction {
        i_type: InstrType::Rra,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x20] = Instruction {
        i_type: InstrType::Jr,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::NotZ,
    };
    table[0x21] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm16ToReg16,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x22] = Instruction {
        i_type: InstrType::Ldi,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x23] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg16,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x24] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::H,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x25] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::H,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x26] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::H,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x27] = Instruction {
        i_type: InstrType::Daa,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x28] = Instruction {
        i_type: InstrType::Jr,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::Z,
    };
    table[0x29] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg16ToReg16,
        reg1: RegType::HL,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x2A] = Instruction {
        i_type: InstrType::Ldi,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x2B] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg16,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x2C] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::L,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x2D] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::L,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x2E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::L,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x2F] = Instruction {
        i_type: InstrType::Cpl,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x30] = Instruction {
        i_type: InstrType::Jr,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::NotC,
    };
    table[0x31] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm16ToReg16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x32] = Instruction {
        i_type: InstrType::Ldd,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x33] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x34] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Mem,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x35] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Mem,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x36] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::ImmToMem,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x37] = Instruction {
        i_type: InstrType::Scf,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x38] = Instruction {
        i_type: InstrType::Jr,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::C,
    };
    table[0x39] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg16ToReg16,
        reg1: RegType::HL,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0x3A] = Instruction {
        i_type: InstrType::Ldd,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x3B] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x3C] = Instruction {
        i_type: InstrType::Inc,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x3D] = Instruction {
        i_type: InstrType::Dec,
        address_mode: AddressMode::Reg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x3E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x3F] = Instruction {
        i_type: InstrType::Ccf,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x40] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x41] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x42] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x43] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x44] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x45] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x46] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::B,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x47] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::B,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x48] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x49] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x4A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x4B] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x4C] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x4D] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x4E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::C,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x4F] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::C,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x50] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x51] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x52] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x53] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x54] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x55] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x56] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::D,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x57] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::D,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x58] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x59] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x5A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x5B] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x5C] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x5D] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x5E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::E,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x5F] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::E,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x60] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x61] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x62] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x63] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x64] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x65] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x66] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::H,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x67] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::H,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x68] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x69] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x6A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x6B] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x6C] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x6D] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x6E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::L,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x6F] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::L,
        reg2: RegType::A,
        cond_type: CondType::None,
    };

    table[0x70] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x71] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x72] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x73] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x74] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x75] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x76] = Instruction {
        i_type: InstrType::Halt,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0x77] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::HL,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x78] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x79] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x7A] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x7B] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x7C] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x7D] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x7E] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x7F] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x80] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x81] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x82] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x83] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x84] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x85] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x86] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x87] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x88] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x89] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x8A] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x8B] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x8C] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x8D] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x8E] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x8F] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x90] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x91] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x92] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x93] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x94] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x95] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x96] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x97] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0x98] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0x99] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0x9A] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0x9B] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0x9C] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0x9D] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0x9E] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0x9F] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xA0] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0xA1] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0xA2] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0xA3] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0xA4] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0xA5] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0xA6] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xA7] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xA8] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0xA9] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0xAA] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0xAB] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0xAC] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0xAD] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0xAE] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xAF] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xB0] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0xB1] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0xB2] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0xB3] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0xB4] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0xB5] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0xB6] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xB7] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xB8] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::B,
        cond_type: CondType::None,
    };
    table[0xB9] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0xBA] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::D,
        cond_type: CondType::None,
    };
    table[0xBB] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::E,
        cond_type: CondType::None,
    };
    table[0xBC] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::H,
        cond_type: CondType::None,
    };
    table[0xBD] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::L,
        cond_type: CondType::None,
    };
    table[0xBE] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xBF] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Reg8ToReg8,
        reg1: RegType::A,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xC0] = Instruction {
        i_type: InstrType::Ret,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::NotZ,
    };
    table[0xC1] = Instruction {
        i_type: InstrType::Pop,
        address_mode: AddressMode::Implied,
        reg1: RegType::BC,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xC2] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Imm16,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::NotZ,
    };
    table[0xC3] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Imm16,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xC4] = Instruction {
        i_type: InstrType::Call,
        address_mode: AddressMode::Imm16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::NotZ,
    };
    table[0xC5] = Instruction {
        i_type: InstrType::Push,
        address_mode: AddressMode::Reg16ToMem,
        reg1: RegType::SP,
        reg2: RegType::BC,
        cond_type: CondType::None,
    };
    table[0xC6] = Instruction {
        i_type: InstrType::Add,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xC7] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x00),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xC8] = Instruction {
        i_type: InstrType::Ret,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::Z,
    };
    table[0xC9] = Instruction {
        i_type: InstrType::Ret,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xCA] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Imm16,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::Z,
    };
    table[0xCB] = Instruction {
        i_type: InstrType::PrefixCB,
        address_mode: AddressMode::Imm8,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xCC] = Instruction {
        i_type: InstrType::Call,
        address_mode: AddressMode::Imm16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::Z,
    };
    table[0xCD] = Instruction {
        i_type: InstrType::Call,
        address_mode: AddressMode::Imm16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xCE] = Instruction {
        i_type: InstrType::Addc,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xCF] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x08),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xD0] = Instruction {
        i_type: InstrType::Ret,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::NotC,
    };
    table[0xD1] = Instruction {
        i_type: InstrType::Pop,
        address_mode: AddressMode::Implied,
        reg1: RegType::DE,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xD2] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Imm16,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::NotC,
    };
    table[0xD3] = INVALID_INSTR;
    table[0xD4] = Instruction {
        i_type: InstrType::Call,
        address_mode: AddressMode::Imm16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::NotC,
    };
    table[0xD5] = Instruction {
        i_type: InstrType::Push,
        address_mode: AddressMode::Reg16ToMem,
        reg1: RegType::SP,
        reg2: RegType::DE,
        cond_type: CondType::None,
    };
    table[0xD6] = Instruction {
        i_type: InstrType::Sub,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xD7] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x10),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xD8] = Instruction {
        i_type: InstrType::Ret,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::C,
    };
    table[0xD9] = Instruction {
        i_type: InstrType::Reti,
        address_mode: AddressMode::Implied,
        reg1: RegType::PC,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xDA] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Imm16,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::C,
    };
    table[0xDB] = INVALID_INSTR;
    table[0xDC] = Instruction {
        i_type: InstrType::Call,
        address_mode: AddressMode::Imm16,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::C,
    };
    table[0xDD] = INVALID_INSTR;
    table[0xDE] = Instruction {
        i_type: InstrType::Sbc,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xDF] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x18),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xE0] = Instruction {
        i_type: InstrType::Ldh,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xE1] = Instruction {
        i_type: InstrType::Pop,
        address_mode: AddressMode::Implied,
        reg1: RegType::HL,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xE2] = Instruction {
        i_type: InstrType::Ldh,
        address_mode: AddressMode::Implied,
        reg1: RegType::C,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xE3] = INVALID_INSTR;
    table[0xE4] = INVALID_INSTR;
    table[0xE5] = Instruction {
        i_type: InstrType::Push,
        address_mode: AddressMode::Reg16ToMem,
        reg1: RegType::SP,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xE6] = Instruction {
        i_type: InstrType::And,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xE7] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x20),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xE8] = Instruction {
        i_type: InstrType::Adds,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::SP,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xE9] = Instruction {
        i_type: InstrType::Jp,
        address_mode: AddressMode::Reg16,
        reg1: RegType::HL,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xEA] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg8ToMem,
        reg1: RegType::None,
        reg2: RegType::A,
        cond_type: CondType::None,
    };
    table[0xEB] = INVALID_INSTR;
    table[0xEC] = INVALID_INSTR;
    table[0xED] = INVALID_INSTR;
    table[0xEE] = Instruction {
        i_type: InstrType::Xor,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xEF] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x28),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xF0] = Instruction {
        i_type: InstrType::Ldh,
        address_mode: AddressMode::Implied,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xF1] = Instruction {
        i_type: InstrType::Pop,
        address_mode: AddressMode::Implied,
        reg1: RegType::AF,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xF2] = Instruction {
        i_type: InstrType::Ldh,
        address_mode: AddressMode::Implied,
        reg1: RegType::A,
        reg2: RegType::C,
        cond_type: CondType::None,
    };
    table[0xF3] = Instruction {
        i_type: InstrType::Di,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xF4] = INVALID_INSTR;
    table[0xF5] = Instruction {
        i_type: InstrType::Push,
        address_mode: AddressMode::Reg16ToMem,
        reg1: RegType::SP,
        reg2: RegType::AF,
        cond_type: CondType::None,
    };
    table[0xF6] = Instruction {
        i_type: InstrType::Or,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xF7] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x30),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xF8] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::AdjRegToReg,
        reg1: RegType::HL,
        reg2: RegType::SP,
        cond_type: CondType::None,
    };
    table[0xF9] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::Reg16ToReg16,
        reg1: RegType::SP,
        reg2: RegType::HL,
        cond_type: CondType::None,
    };
    table[0xFA] = Instruction {
        i_type: InstrType::Ld,
        address_mode: AddressMode::MemToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xFB] = Instruction {
        i_type: InstrType::Ei,
        address_mode: AddressMode::Implied,
        reg1: RegType::None,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xFC] = INVALID_INSTR;
    table[0xFD] = INVALID_INSTR;
    table[0xFE] = Instruction {
        i_type: InstrType::Cp,
        address_mode: AddressMode::Imm8ToReg8,
        reg1: RegType::A,
        reg2: RegType::None,
        cond_type: CondType::None,
    };
    table[0xFF] = Instruction {
        i_type: InstrType::Rst,
        address_mode: AddressMode::Fixed(0x38),
        reg1: RegType::PC,
        reg2: RegType::None,
        cond_type: CondType::None,
    };

    table
};
