// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! 16-bit address bus. Memory mapping:
//!
//! 0x0000 - 0x3FFF : ROM Bank 0
//! 0x4000 - 0x7FFF : ROM Bank 01-NN - Switchable
//! 0x8000 - 0x97FF : CHR RAM (VRAM)
//! 0x9800 - 0x9BFF : BG Map 1 (VRAM)
//! 0x9C00 - 0x9FFF : BG Map 2 (VRAM)
//! 0xA000 - 0xBFFF : External RAM (Cartridge)
//! 0xC000 - 0xCFFF : RAM Bank 0
//! 0xD000 - 0xDFFF : RAM Bank 1-7 - switchable - GBC only
//! 0xE000 - 0xFDFF : Reserved - Echo RAM
//! 0xFE00 - 0xFE9F : Object Attribute Memory
//! 0xFEA0 - 0xFEFF : Reserved - Unusable
//! 0xFF00 - 0xFF7F : I/O Registers
//! 0xFF80 - 0xFFFE : Zero Page (HRAM)
//! 0xFFFF - 0xFFFF : Interrupt Enable register

pub mod joypad;
pub mod lcd;
mod timer;

use serde::{Deserialize, Serialize};

use crate::apu::Apu;
use crate::cart::Cartridge;
use crate::ppu::Ppu;
use joypad::Joypad;
use lcd::Lcd;
use timer::Timer;

pub const OPEN_BUS_DATA: u8 = 0xFF;

#[derive(Serialize, Deserialize)]
pub struct Bus {
    pub ppu: Ppu,
    pub apu: Apu,
    cartridge: Cartridge,

    #[serde(with = "serde_bytes")]
    wram: [u8; 0x2000],

    // Hardware Registers
    pub joypad: Joypad,
    serial: [u8; 2],
    timer: Timer,
    interrupt_flag: u8,
    pub lcd: Lcd,

    #[serde(with = "serde_bytes")]
    hram: [u8; 0x80],

    ie: u8,
}

impl Bus {
    pub fn new(cartridge: Cartridge) -> Bus {
        Bus {
            ppu: Ppu::new(),
            apu: Apu::new(),
            cartridge,
            wram: [0; 0x2000],
            joypad: Joypad::new(),
            serial: [0x00, 0x7E],
            timer: Timer::new(),
            interrupt_flag: 0xE1,
            lcd: Lcd::new(),
            hram: [0; 0x80],
            ie: 0,
        }
    }

    /// Tick the timer, the DMA and the PPU.
    ///
    /// Interrupts:
    /// - Timer interrupt if timer TIMA register overflows.
    /// - VBlank interrupt when PPU switches to VBlank mode.
    /// - LCD interrupt when PPU triggers it.
    ///
    /// Each M cycle are 4 timer cycles.
    /// The DMA is ticked only if transferring.
    pub fn tick(&mut self, m_cycles: u8) {
        for _ in 0..m_cycles {
            // DMA
            if let Some(mut dma) = self.lcd.dma.take()
                && !dma.tick(self)
            {
                self.lcd.dma = Some(dma);
            }

            // T cycles (1 M-cycles = 4 T-cycles)
            for _ in 0..4 {
                // Timer
                if self.timer.tick() {
                    self.interrupt_flag |= 1 << 2;
                }

                // PPU
                let (vblank_interrupt, lcd_interrupt) = self.ppu.tick(&mut self.lcd);
                if vblank_interrupt {
                    self.interrupt_flag |= 1;
                }
                if lcd_interrupt {
                    self.interrupt_flag |= 1 << 1;
                }

                // APU
                self.apu.tick();
            }
        }
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            // ROM
            0x0000..=0x7FFF => self.cartridge.read(address),
            // Char/Map
            0x8000..=0x9FFF => self.ppu.vram_read(address),
            // Cartridge RAM
            0xA000..=0xBFFF => self.cartridge.read(address),
            // Working RAM
            0xC000..=0xDFFF => self.wram_read(address),
            // Echo RAM - reserved
            // All reads and writes to this range have the same effect
            // as reads and writes to 0xC000-0xDFFF
            0xE000..=0xFDFF => self.wram_read(address - 0x2000),
            // Object Attribute Memory
            0xFE00..=0xFE9F => match self.lcd.dma {
                Some(_) => 0xFF, // If dma transferring return 0xFF
                None => self.ppu.oam_read(address),
            },
            // Reserved - Unusable
            0xFEA0..=0xFEFF => OPEN_BUS_DATA,
            // I/O Registers
            0xFF00..=0xFF7F => self.io_read(address),
            // Zero Page (HRAM)
            0xFF80..=0xFFFE => self.hram_read(address),
            // Interrupt Enable register
            0xFFFF => self.ie,
        }
    }

    fn io_read(&self, address: u16) -> u8 {
        match address {
            // Mapped registers
            0xFF00 => self.joypad.read(),
            0xFF01 => self.serial[0],
            0xFF02 => self.serial[1],
            0xFF04..=0xFF07 => self.timer.read(address),
            0xFF0F => self.interrupt_flag,
            0xFF10..=0xFF26 => self.apu.read(address),
            0xFF30..=0xFF3F => self.apu.read(address),
            0xFF40..=0xFF4B => self.lcd.read(address),
            0xFF4C..=0xFF4D => 0, // CGB only: KEY0 and KEY1
            0xFF4F => 0,          // CGB: VRAM Bank Select
            0xFF50 => 0,          // TODO: Boot ROM mapping control
            0xFF51..=0xFF56 => 0, // CGB only: VRAM DMA + IR port
            0xFF68..=0xFF6C => 0, // CGB only: BJ/OBJ palettes + OBJ priority mode
            0xFF70 => 0,          // CGB only: WRAM bank select

            // Unmapped IO registers read 0xFF (no source)
            0xFF03 => OPEN_BUS_DATA,
            0xFF08..=0xFF0E => OPEN_BUS_DATA,
            0xFF27..=0xFF2F => OPEN_BUS_DATA,
            0xFF4E => OPEN_BUS_DATA,
            0xFF57..=0xFF67 => OPEN_BUS_DATA,
            0xFF6D..=0xFF6F => OPEN_BUS_DATA,
            0xFF71..=0xFF7F => OPEN_BUS_DATA,

            // OOB for method
            0..0xFF00 => unreachable!(),
            0xFF80..=u16::MAX => unreachable!(),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            // ROM
            0x0000..=0x7FFF => self.cartridge.write(address, value),
            // Char/Map
            0x8000..=0x9FFF => self.ppu.vram_write(address, value),
            // Cartridge RAM
            0xA000..=0xBFFF => self.cartridge.write(address, value),
            // Working RAM
            0xC000..=0xDFFF => self.wram_write(address, value),
            // Echo RAM - reserved
            0xE000..=0xFDFF => self.wram_write(address - 0x2000, value),
            // Object Attribute Memory
            0xFE00..=0xFE9F => {
                // Can only write to OAM when DMA is not transferring
                if self.lcd.dma.is_none() {
                    self.ppu.oam_write(address, value)
                }
            }
            // Reserved - Unusable
            0xFEA0..=0xFEFF => {} // Writes in reserved memory are void
            // I/O Registers
            0xFF00..=0xFF7F => self.io_write(address, value),
            // Zero Page (HRAM)
            0xFF80..=0xFFFE => self.hram_write(address, value),
            // Interrupt Disable register
            0xFFFF => self.ie = value,
        }
    }

    fn io_write(&mut self, address: u16, value: u8) {
        match address {
            0xFF00 => self.joypad.write(value),
            0xFF01 => self.serial[0] = value,
            0xFF02 => {
                self.serial[1] = value;
                print!("{}", self.serial[0] as char);
            }
            0xFF04..=0xFF07 => self.timer.write(address, value),
            0xFF0F => self.interrupt_flag = value,
            0xFF10..=0xFF26 => self.apu.write(address, value),
            0xFF30..=0xFF3F => self.apu.write(address, value),
            0xFF40..=0xFF4B => self.lcd.write(address, value),
            0xFF4C..=0xFF4D => {} // CGB only: KEY0 and KEY1
            0xFF4F => {}          // CGB: VRAM Bank Select
            0xFF50 => {}          // TODO: Boot ROM mapping control
            0xFF51..=0xFF56 => {} // CGB only: VRAM DMA + IR port
            0xFF68..=0xFF6C => {} // CGB only: BJ/OBJ palettes + OBJ priority mode
            0xFF70 => {}          // CGB only: WRAM bank select

            // Unmapped IO registers, voids write
            0xFF03 => {}
            0xFF08..=0xFF0E => {}
            0xFF27..=0xFF2F => {}
            0xFF4E => {}
            0xFF57..=0xFF67 => {}
            0xFF6D..=0xFF6F => {}
            0xFF71..=0xFF7F => {}

            // OOB for method
            0..0xFF00 => unreachable!(),
            0xFF80..=u16::MAX => unreachable!(),
        }
    }

    fn wram_read(&self, address: u16) -> u8 {
        self.wram[address as usize - 0xC000]
    }

    fn wram_write(&mut self, address: u16, value: u8) {
        self.wram[address as usize - 0xC000] = value;
    }

    fn hram_read(&self, address: u16) -> u8 {
        self.hram[address as usize - 0xFF80]
    }

    fn hram_write(&mut self, address: u16, value: u8) {
        self.hram[address as usize - 0xFF80] = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cart::test_utils;

    #[test]
    fn test_serialization() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(test_serialization_impl)
            .unwrap()
            .join()
            .unwrap();
    }

    fn test_serialization_impl() {
        let filename = "./TEST_BUS_SERDE.gb";
        let rom = test_utils::TestRom::new(filename);
        let cart = Cartridge::load(&rom.path).unwrap();

        let mut bus = Bus::new(cart);
        bus.wram[0x1234] = 0x56;
        bus.interrupt_flag = 0x2F;
        bus.hram[0x50] = 0x50;

        let serialized = rmp_serde::to_vec(&bus).unwrap();
        let deserialized: Bus = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(bus.wram[0x1234], deserialized.wram[0x1234]);
        assert_eq!(bus.interrupt_flag, deserialized.interrupt_flag);
        assert_eq!(bus.hram[0x50], deserialized.hram[0x50]);
    }

    #[test]
    fn test_echo_ram() {
        let filename = "./TEST_BUS_ECHO.gb";
        let rom = test_utils::TestRom::new(filename);
        let cart = Cartridge::load(&rom.path).unwrap();
        let mut bus = Bus::new(cart);

        // Read
        bus.wram[0x1234] = 0x56;
        assert_eq!(bus.read(0xD234), bus.read(0xF234));

        // Write
        bus.write(0xE067, 0x67);
        assert_eq!(bus.read(0xC067), 0x67);
    }

    #[test]
    fn test_timer_overflow() {
        const DIV: u16 = 0xFF04;
        const TIMA: u16 = 0xFF05;
        const TMA: u16 = 0xFF06;
        const TAC: u16 = 0xFF07;
        const IF: u16 = 0xFF0F;
        const TIMER_INTERRUPT: u8 = 1 << 2;

        let filename = "./TEST_TIMER_OVERFLOW.gb";
        let rom = test_utils::TestRom::new(filename);
        let cart = Cartridge::load(&rom.path).unwrap();
        let mut bus = Bus::new(cart);

        // Reset the timer and disable it while configuring.
        bus.write(TAC, 0);
        bus.write(DIV, 0);
        bus.write(IF, 0);

        bus.write(TMA, 0x42);
        bus.write(TIMA, 0xFE);
        bus.write(TAC, 0b101); // Enabled, increment every 16 T-cycles.

        // First increment: 0xFE -> 0xFF.
        bus.tick(4); // 16 T-cycles
        assert_eq!(bus.read(TIMA), 0xFF);
        assert_eq!(bus.read(IF) & TIMER_INTERRUPT, 0);

        // Second increment: overflow to 0x00.
        bus.tick(4); // 16 T-cycles
        assert_eq!(bus.read(TIMA), 0x00);
        assert_eq!(bus.read(IF) & TIMER_INTERRUPT, 0);

        // After 4 more T-cycles, TIMA reloads from TMA
        // and the timer interrupt is requested.
        bus.tick(1);
        assert_eq!(bus.read(TIMA), 0x42);
        assert_ne!(bus.read(IF) & TIMER_INTERRUPT, 0);
    }
}
