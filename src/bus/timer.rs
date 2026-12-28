// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Timer {
    counter: u16, // Internal hidden counter, top 8 bits are the Divider register (div)
    tima: u8,     // Timer counter
    tma: u8,      // Timer modulo
    tac: u8,      // Timer control

    // When tima overflows, an interrupt is requested after 1 M-cycle.
    overflow: bool,
}

impl Timer {
    pub fn new() -> Timer {
        Timer {
            counter: 0xABCC,
            tima: 0,
            tma: 0,
            tac: 0,
            overflow: false,
        }
    }

    /// Read from memory mapped addresses.
    ///
    /// TIMA, TMA and TAC are read normally.
    /// DIV is the most significant byte of the internal counter.
    pub fn read(&self, address: u16) -> u8 {
        match address {
            0xFF04 => self.counter.to_be_bytes()[0], // div is top 8 bits of the counter
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac,
            _ => unreachable!("Timer memory region is 0xFF04 - 0xFF077"),
        }
    }

    /// Write to memory mapped addresses.
    ///
    /// TIMA, TMA and TAC are read normally.
    /// Writing to DIV resets the internal counter.
    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF04 => {
                let falling_edge = self.change_counter(0); // Writing to div resets it
                if falling_edge {
                    self.increment_tima();
                }
            }
            0xFF05 => {
                self.overflow = false; // Writing to tima overwrites overflow
                self.tima = value;
            }
            0xFF06 => self.tma = value,
            0xFF07 => {
                // Changing frequency can trigger a TIMA increment
                // if the change in selected DIV bits causes a falling edge
                let counter_bit_before = {
                    let frequency = self.get_frequency();
                    self.counter & frequency == frequency
                };
                self.tac = value;
                let counter_bit_after = {
                    let frequency = self.get_frequency();
                    self.counter & frequency == frequency
                };

                let falling_edge = counter_bit_before && !counter_bit_after;
                if falling_edge {
                    self.increment_tima();
                }
            }
            _ => unreachable!("Timer memory region is 0xFF04 - 0xFF077"),
        }
    }

    /// Get frequency bits from TAC register
    fn get_frequency(&self) -> u16 {
        // Frequency of TIMA update is given by bits 0, 1 of TAC
        match self.tac & 0b0000_0011 {
            0b0000_0000 => 1 << 9, // 256
            0b0000_0001 => 1 << 3, // 4
            0b0000_0010 => 1 << 5, // 16
            0b0000_0011 => 1 << 7, // 64
            _ => unreachable!(),
        }
    }

    /// Sets the internal counter to value.
    /// Returns true if a falling edge is detected.
    fn change_counter(&mut self, value: u16) -> bool {
        let frequency = self.get_frequency();

        // Increment internal counter and check if frequency bit flipped
        let counter_bit_before = self.counter & frequency == frequency;

        self.counter = value;

        let counter_bit_after = self.counter & frequency == frequency;
        // let counter_flipped = counter_bit_before && !counter_bit_after; // Falling edge
        counter_bit_before && !counter_bit_after // Falling edge
    }

    /// Increment TIMA register if TAC enables it.
    fn increment_tima(&mut self) {
        let tac_enable = (self.tac & 0b0000_0100) == 0b0000_0100;
        if tac_enable {
            // Set to TMA if overflows
            let (new_tima, overflow) = self.tima.overflowing_add(1);
            self.tima = match overflow {
                true => {
                    self.overflow = true;
                    0x00
                }
                false => new_tima,
            };
        }
    }

    /// Tick the timer.
    ///
    /// Returns true if requesting an interrupt.
    /// Internal counter is always incremented.
    /// TIMA is incremented by the frequency specified by the TAC, if TAC enables it.
    /// If TIMA overflows it is reset to TMA, and this functions returns true.
    pub fn tick(&mut self) -> bool {
        let mut interrupt = false;

        // Internal counter increments regardless of tac_enable
        let falling_edge = self.change_counter(self.counter.wrapping_add(1));

        // If tima overflew, the interrupt is requested 4 T-cycles later.
        // We can just check if the counter is a multiple of 4. Since it is also
        // divides the minimum frequency, the overflow can only happen on a
        // multiple of 4.
        if self.overflow && self.counter.is_multiple_of(4) {
            interrupt = true;
            self.tima = self.tma;
            self.overflow = false;
        }

        if falling_edge {
            self.increment_tima();
        }
        interrupt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to tick the clock n times, returns true if an interrupt happened.
    fn tick_n(timer: &mut Timer, cycles: usize) -> bool {
        let mut interrupt = false;
        for _ in 0..cycles {
            interrupt |= timer.tick();
        }
        interrupt
    }

    #[test]
    fn test_read_write() {
        let mut timer = Timer::new();

        // DIV
        assert_eq!(0xAB, timer.read(0xFF04));
        timer.write(0xFF04, 0x12);
        assert_eq!(0x00, timer.read(0xFF04));

        // TIMA
        assert_eq!(0x00, timer.read(0xFF05));
        timer.write(0xFF05, 0x12);
        assert_eq!(0x12, timer.read(0xFF05));

        // TMA
        assert_eq!(0x00, timer.read(0xFF06));
        timer.write(0xFF06, 0x34);
        assert_eq!(0x34, timer.read(0xFF06));

        // TAC
        assert_eq!(0x00, timer.read(0xFF07));
        timer.write(0xFF07, 0x56);
        assert_eq!(0x56, timer.read(0xFF07));
    }

    #[test]
    fn test_divider_frequency() {
        let mut timer = Timer::new();

        timer.write(0xFF04, 0);
        timer.write(0xFF07, 0); // Timer disabled

        assert!(!tick_n(&mut timer, 255));
        assert_eq!(0x00, timer.read(0xFF04));

        assert!(!timer.tick());
        assert_eq!(0x01, timer.read(0xFF04));

        // DIV keeps advancing while TIMA is disabled.
        assert!(!tick_n(&mut timer, 1024 - 256));
        assert_eq!(0x04, timer.read(0xFF04));
        assert_eq!(0x00, timer.read(0xFF05));
    }

    #[test]
    fn test_timer_frequencies() {
        for (select, period) in [(0b00, 1024), (0b01, 16), (0b10, 64), (0b11, 256)] {
            let mut timer = Timer::new();

            timer.write(0xFF04, 0);
            timer.write(0xFF05, 0);
            timer.write(0xFF07, 0x04 | select);

            assert!(!tick_n(&mut timer, period - 1));
            assert_eq!(0x00, timer.read(0xFF05));

            assert!(!timer.tick());
            assert_eq!(
                0x01,
                timer.read(0xFF05),
                "Wrong period for TAC selection {select:02b}"
            );
        }
    }

    #[test]
    fn test_overflow_delay() {
        let mut timer = Timer::new();

        timer.write(0xFF04, 0);
        timer.write(0xFF05, 0xFF);
        timer.write(0xFF06, 0xAA);
        timer.write(0xFF07, 0x05);

        assert!(!tick_n(&mut timer, 15));
        assert_eq!(0xFF, timer.read(0xFF05));

        // Overflow: TIMA becomes zero, but there is no interrupt yet.
        assert!(!timer.tick());
        assert_eq!(0x00, timer.read(0xFF05));

        // Three more T-cycles; still waiting for reload.
        assert!(!tick_n(&mut timer, 3));
        assert_eq!(0x00, timer.read(0xFF05));

        // Fourth T-cycle after overflow: reload and interrupt.
        assert!(timer.tick());
        assert_eq!(0xAA, timer.read(0xFF05));
    }

    #[test]
    fn test_div_write_can_increment_tima() {
        let mut timer = Timer::new();

        timer.write(0xFF04, 0);
        timer.write(0xFF05, 0);
        timer.write(0xFF07, 0x05);

        assert!(!tick_n(&mut timer, 8));
        assert_eq!(0x00, timer.read(0xFF05));

        // DIV reset causes a falling edge of the selected divider bit.
        timer.write(0xFF04, 0);

        assert_eq!(0x01, timer.read(0xFF05));
    }

    #[test]
    fn test_tac_write_can_increment_tima() {
        let mut timer = Timer::new();

        timer.write(0xFF04, 0);
        timer.write(0xFF05, 0);
        timer.write(0xFF07, 0x05);

        assert!(!tick_n(&mut timer, 8));
        assert_eq!(0x00, timer.read(0xFF05));

        // Switch from selected bit 3 to bit 9 while bit 3 is high.
        timer.write(0xFF07, 0x04);

        assert_eq!(0x01, timer.read(0xFF05));
    }

    #[test]
    fn test_tima_write_cancels_pending_reload() {
        let mut timer = Timer::new();

        timer.write(0xFF04, 0);
        timer.write(0xFF05, 0xFF);
        timer.write(0xFF06, 0xAA);
        timer.write(0xFF07, 0x05);

        assert!(!tick_n(&mut timer, 16));
        assert_eq!(0x00, timer.read(0xFF05));

        timer.write(0xFF05, 0x55);

        assert!(!tick_n(&mut timer, 4));
        assert_eq!(0x55, timer.read(0xFF05));
    }
}
