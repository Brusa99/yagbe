// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum JoypadButton {
    A,
    B,
    Select,
    Start,
    Right,
    Left,
    Up,
    Down,
}

#[derive(Serialize, Deserialize)]
pub struct Joypad {
    #[serde(skip)]
    button_states: [bool; 8], // [A, B, Select, Start, Right, ..., Down]. // True means pressed

    // false(0) means select
    select_buttons: bool,
    select_dpad: bool,
}

impl Joypad {
    pub fn new() -> Joypad {
        Joypad {
            select_buttons: false,
            select_dpad: false,
            button_states: [false; 8],
        }
    }

    /// Read from 0xFF00. A button being pressed is seen as the corresponding bit being 0, not 1.
    pub fn read(&self) -> u8 {
        // Compose nibbles
        let hi = u8::from(self.select_buttons) << 5 | u8::from(self.select_dpad) << 4;

        // Lower nibble read 0xF if both select modes are off (off == true)
        let mut lo = 0xF;
        if !self.select_buttons {
            for (idx, button) in self.button_states.iter().enumerate().take(4) {
                if *button {
                    lo &= !(1 << idx)
                }
            }
        }
        if !self.select_dpad {
            for idx in 0..4 {
                if self.button_states[idx + 4] {
                    lo &= !(1 << idx)
                }
            }
        }

        hi | lo
    }

    /// Lower nibble is read only
    pub fn write(&mut self, value: u8) {
        let mask = value & 0b110000;

        self.select_buttons = mask & (1 << 5) != 0;
        self.select_dpad = mask & (1 << 4) != 0;
    }

    pub fn process_input(&mut self, button: &JoypadButton, press: bool) {
        let idx = match button {
            JoypadButton::A => 0,
            JoypadButton::B => 1,
            JoypadButton::Select => 2,
            JoypadButton::Start => 3,
            JoypadButton::Right => 4,
            JoypadButton::Left => 5,
            JoypadButton::Up => 6,
            JoypadButton::Down => 7,
        };
        self.button_states[idx] = press;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_no_select() {
        let joypad = Joypad {
            select_buttons: true,
            select_dpad: true,
            button_states: [false, false, true, false, true, false, false, true],
        };

        let val = joypad.read();
        assert_eq!(val, 0x3F);
    }

    #[test]
    fn test_read_select_buttons() {
        let joypad = Joypad {
            select_buttons: false,
            select_dpad: true,
            button_states: [false, false, true, false, true, false, false, true],
        };

        let val = joypad.read();
        assert_eq!(val, 0b01_1011);
    }

    #[test]
    fn test_read_select_dpad() {
        let joypad = Joypad {
            select_buttons: true,
            select_dpad: false,
            button_states: [false, false, true, false, true, false, false, true],
        };

        let val = joypad.read();
        assert_eq!(val, 0b10_0110);
    }

    #[test]
    fn test_process_input_buttons() {
        let mut joypad = Joypad {
            select_buttons: false,
            select_dpad: true,
            button_states: [false, false, true, false, true, false, false, true],
        };

        joypad.process_input(&JoypadButton::A, true);
        joypad.process_input(&JoypadButton::Select, false);

        assert_eq!(joypad.read(), 0b01_1110);
    }

    #[test]
    fn test_process_input_dpad() {
        let mut joypad = Joypad {
            select_buttons: true,
            select_dpad: false,
            button_states: [false, false, true, false, true, false, false, true],
        };

        joypad.process_input(&JoypadButton::Left, true);
        joypad.process_input(&JoypadButton::Down, false);

        assert_eq!(joypad.read(), 0b10_1100);
    }
}
