// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

#[derive(Debug)]
pub enum CondType {
    None,
    Z,
    NotZ,
    C,
    NotC,
}

pub enum Flag {
    Z, // Zero flag
    N, // Subtraction flag (BCD)
    H, // Half Carry flag (BCD)
    C, // Carry flag
}

/// Read a bit of the flag byte
fn read_flag(byte: u8, flag: Flag) -> bool {
    match flag {
        Flag::Z => (byte >> 7) & 1 == 1,
        Flag::N => (byte >> 6) & 1 == 1,
        Flag::H => (byte >> 5) & 1 == 1,
        Flag::C => (byte >> 4) & 1 == 1,
    }
}

/// Given a condition type and the F register, checks if satisfied.
pub fn check_cond(cond: &CondType, f: u8) -> bool {
    let z = read_flag(f, Flag::Z);
    let _n = read_flag(f, Flag::N);
    let _h = read_flag(f, Flag::H);
    let c = read_flag(f, Flag::C);
    match cond {
        CondType::None => true,
        CondType::Z => z,
        CondType::NotZ => !z,
        CondType::C => c,
        CondType::NotC => !c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_bit_is_read() {
        let b = 0b0011_0101;
        assert!(!read_flag(b, Flag::Z));
        assert!(!read_flag(b, Flag::N));
        assert!(read_flag(b, Flag::H));
        assert!(read_flag(b, Flag::C));
    }

    #[test]
    fn test_conditions() {
        let b = 0b0011_0101;
        let check = check_cond(&CondType::None, b);
        assert!(check);

        let b = 0b0001_0000;
        let check = check_cond(&CondType::C, b);
        assert!(check);

        let b = 0b0000_0000;
        let check = check_cond(&CondType::C, b);
        assert!(!check);

        let b = 0b0001_0000;
        let check = check_cond(&CondType::NotC, b);
        assert!(!check);

        let b = 0b0000_0000;
        let check = check_cond(&CondType::NotC, b);
        assert!(check);

        let b = 0b1000_0000;
        let check = check_cond(&CondType::Z, b);
        assert!(check);

        let b = 0b0000_0000;
        let check = check_cond(&CondType::Z, b);
        assert!(!check);

        let b = 0b1000_0000;
        let check = check_cond(&CondType::NotZ, b);
        assert!(!check);

        let b = 0b0000_0000;
        let check = check_cond(&CondType::NotZ, b);
        assert!(check);
    }
}
