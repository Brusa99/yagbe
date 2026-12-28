// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use serde::{Deserialize, Serialize};

use crate::bus::Bus;
use crate::ppu::{PpuMode, XRES, YRES};

const DEFAULT_COLORS: [u32; 4] = [0xFFFFFFFF, 0xFFAAAAAA, 0xFF555555, 0xFF000000];

#[derive(Serialize, Deserialize)]
pub struct Lcd {
    // Registers
    lcdc: u8,    // LCD Control
    lcds: u8,    // LCD Status
    pub scy: u8, // Scroll Y
    pub scx: u8, // Scroll X
    pub ly: u8,
    lyc: u8, // LY Compare
    pub dma: Option<Dma>,
    dma_register: u8,
    bgp: u8,      // BG Palette
    obp: [u8; 2], // Object Palette
    pub wy: u8,   // Window Y position
    pub wx: u8,   // Window X + 7

    // Rendering
    #[serde(skip, default = "default_buffer")]
    pub screen_buffer: [u32; XRES * YRES],

    pub bg_colors: [u32; 4],
    pub obp0_colors: [u32; 4],
    pub obp1_colors: [u32; 4],
}

/// Default for serde: screen_buffer
fn default_buffer() -> [u32; XRES * YRES] {
    [0; XRES * YRES]
}

impl Lcd {
    pub fn new() -> Lcd {
        let mut lcd = Lcd {
            lcdc: 0x91,
            lcds: 0,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            dma: None,
            dma_register: 0xFF,
            bgp: 0xFC,
            obp: [0xFF, 0xFF],
            wy: 0,
            wx: 0,
            screen_buffer: [0; XRES * YRES],
            bg_colors: DEFAULT_COLORS,
            obp0_colors: DEFAULT_COLORS,
            obp1_colors: DEFAULT_COLORS,
        };
        lcd.set_mode(PpuMode::OamScan);
        lcd
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            0xFF40 => self.lcdc,
            0xFF41 => self.lcds,
            0xFF42 => self.scy,
            0xFF43 => self.scx,
            0xFF44 => self.ly,
            0xFF45 => self.lyc,
            0xFF46 => self.dma_register, // Documented hw behavior: returns value previously written
            0xFF47 => self.bgp,
            0xFF48 => self.obp[0],
            0xFF49 => self.obp[1],
            0xFF4A => self.wy,
            0xFF4B => self.wx,

            _ => unreachable!("Address out of bounds"),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF40 => self.lcdc = value,
            0xFF41 => {
                // bits 0, 1, 2 are read only
                let read_only_bits = self.lcds & 0b111;
                let value_upper = value & !0b111;
                self.lcds = read_only_bits | value_upper;
            }
            0xFF42 => self.scy = value,
            0xFF43 => self.scx = value,
            0xFF44 => {} // LY is read only
            0xFF45 => self.lyc = value,
            0xFF46 => {
                self.dma_register = value;
                self.dma = Some(Dma::new(value));
            }
            0xFF47 => {
                self.bgp = value;
                Self::update_palette(value, &mut self.bg_colors);
            }
            0xFF48 => {
                self.obp[0] = value;
                // Mask of bottom 2 bits since 0 is transparent for objects
                Self::update_palette(value & 0b1111_1100, &mut self.obp0_colors);
            }
            0xFF49 => {
                self.obp[1] = value;
                Self::update_palette(value & 0b1111_1100, &mut self.obp1_colors);
            }
            0xFF4A => self.wy = value,
            0xFF4B => self.wx = value,
            _ => unreachable!("Address out of bounds"),
        }
    }

    fn update_palette(data: u8, p_colors: &mut [u32; 4]) {
        for idx in 0..4 {
            p_colors[idx] = DEFAULT_COLORS[(data >> (idx * 2) & 0b11) as usize];
        }
    }

    pub fn increment_ly(&mut self) -> bool {
        self.ly = self.ly.wrapping_add(1);
        if self.ly == self.lyc {
            self.set_lcds_lyc(true);

            // Request STAT interrupt if LYC == LY condition is set
            if self.get_lcds_lyc_interrupt() {
                return true;
            }
        } else {
            self.set_lcds_lyc(false);
        }
        false
    }

    /// Set bit 2 of LCD Status register: LYC == LY
    fn set_lcds_lyc(&mut self, val: bool) {
        match val {
            true => self.lcds |= 1 << 2,
            false => self.lcds &= !(1 << 2),
        };
    }

    /// Get bit 6 of LCD Control register: Window tile map area
    pub fn get_lcdc_tilemap_area(&self) -> bool {
        ((self.lcdc >> 6) & 1) == 1
    }

    /// Get bit 5 of LCD Control register: Window enable
    pub fn get_lcdc_window_enable(&self) -> bool {
        ((self.lcdc >> 5) & 1) == 1
    }

    /// Get bit 4 of LCD Control register: BG and Window tile data area
    pub fn get_lcdc_bgw_data_area(&self) -> bool {
        ((self.lcdc >> 4) & 1) == 1
    }

    /// Get bit 3 of LCD Control register: BG tile map area
    pub fn get_lcdc_bg_tile_data_area(&self) -> bool {
        ((self.lcdc >> 3) & 1) == 1
    }

    /// Get bit 2 of LCD Control register: OBJ size
    pub fn get_lcdc_obj_size(&self) -> bool {
        ((self.lcdc >> 2) & 1) == 1
    }

    /// Get bit 1 of LCD Control register: OBJ enable
    pub fn get_lcdc_obj_enable(&self) -> bool {
        ((self.lcdc >> 1) & 1) == 1
    }

    /// Get bit 0 of LCD Control register: BG and Window enable/priority
    pub fn get_lcdc_bg_enable(&self) -> bool {
        ((self.lcdc) & 1) == 1
    }

    /// Get bit 6 of LCD Status register: LYC int select
    fn get_lcds_lyc_interrupt(&self) -> bool {
        ((self.lcds >> 6) & 1) == 1
    }

    /// Get bit 3 of LCD Status register: HBlank int select
    pub fn get_lcds_hblank_interrupt(&self) -> bool {
        ((self.lcds >> 3) & 1) == 1
    }

    /// Mode is given by bit 0 and 1 of LCD status register
    pub fn get_mode(&self) -> PpuMode {
        match self.lcds & 0b11 {
            0 => PpuMode::HBlank,
            1 => PpuMode::VBlank,
            2 => PpuMode::OamScan,
            3 => PpuMode::Drawing,
            _ => unreachable!("2 bit range is 0..=3"),
        }
    }

    /// Set the lower two bits of register LCD status according to mode
    pub fn set_mode(&mut self, mode: PpuMode) {
        match mode {
            PpuMode::HBlank => self.lcds &= !0b11, // = (self.lcds & !0b11) | 0b00
            PpuMode::VBlank => self.lcds = (self.lcds & !0b11) | 0b01,
            PpuMode::OamScan => self.lcds = (self.lcds & !0b11) | 0b10,
            PpuMode::Drawing => self.lcds = (self.lcds & !0b11) | 0b11,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Dma {
    byte: u8,
    value: u8,
    start_delay: u8,
}

impl Dma {
    pub fn new(start: u8) -> Dma {
        Dma {
            byte: 0,
            value: start,
            start_delay: 2,
        }
    }

    /// Tick the DMA copy procedure, returns true when it finishes.
    pub fn tick(&mut self, bus: &mut Bus) -> bool {
        if self.start_delay > 0 {
            self.start_delay -= 1;
        } else {
            // constructor value is destination divided by 0x100, so we write to value*0x100
            bus.ppu.oam_write(
                u16::from_le_bytes([self.byte, 0xFE]), // 0xFE00 + byte
                bus.read((self.value as u16 * 0x100) + self.byte as u16),
            );

            self.byte += 1;
        }

        // DMA finishes all bytes up to 0x99 are copied
        self.byte == 0xA0
    }
}

#[cfg(test)]
mod lcd_tests {
    use super::*;

    #[test]
    fn test_increment_ly() {
        let mut lcd = Lcd::new();

        let int = lcd.increment_ly();
        assert_eq!(lcd.ly, 1);
        assert!(!((lcd.lcds >> 2) & 1 == 1)); // LYC
        assert!(!int);

        lcd.ly = 255;
        let int = lcd.increment_ly();
        assert_eq!(lcd.ly, 0);
        assert_eq!((lcd.lcds >> 2) & 1, 1); // LYC
        assert!(!int);
    }

    #[test]
    fn test_mode_setting() {
        let mut lcd = Lcd::new();

        lcd.set_mode(PpuMode::Drawing);
        assert_eq!(lcd.get_mode(), PpuMode::Drawing);

        lcd.set_mode(PpuMode::OamScan);
        assert_eq!(lcd.get_mode(), PpuMode::OamScan);

        lcd.set_mode(PpuMode::HBlank);
        assert_eq!(lcd.get_mode(), PpuMode::HBlank);

        lcd.set_mode(PpuMode::VBlank);
        assert_eq!(lcd.get_mode(), PpuMode::VBlank);
    }

    #[test]
    fn test_serialization() {
        let mut lcd = Lcd::new();
        lcd.dma = Some(Dma::new(2));
        lcd.scx = 2;
        lcd.bg_colors = [1, 2, 3, 4];

        let serialized = rmp_serde::to_vec(&lcd).unwrap();
        let deserialized: Lcd = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(lcd.dma.unwrap().value, deserialized.dma.unwrap().value);
        assert_eq!(lcd.scx, deserialized.scx);
        assert_eq!(lcd.bg_colors[0], deserialized.bg_colors[0]);
        assert_eq!(lcd.obp0_colors[0], deserialized.obp0_colors[0]);
    }
}

#[cfg(test)]
mod dma_tests {
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    use crate::cart::Cartridge;

    use super::*;

    fn setup_bus(test_name: &str) -> Bus {
        let test_name = Path::new(test_name);
        let mut file = fs::File::create(test_name).unwrap();
        let mut rom = vec![0u8; 0x150];
        let checksum: u8 =
            (0x0134..=0x014C).fold(0u8, |acc, addr| acc.wrapping_sub(rom[addr]).wrapping_sub(1));
        rom[0x014D] = checksum;
        file.write_all(&rom).unwrap();

        let cartridge = Cartridge::load(test_name).unwrap();
        let bus = Bus::new(cartridge);

        fs::remove_file(test_name).unwrap();

        bus
    }

    #[test]
    fn test_tick() {
        let mut bus = setup_bus("test_tick");
        let mut dma = Dma::new(0x9F);

        // Case 1: start delay
        assert!(!dma.tick(&mut bus));
        assert_eq!(dma.start_delay, 1);
        assert!(!dma.tick(&mut bus));
        assert_eq!(dma.start_delay, 0);

        // Case 2: copying
        bus.write(0x9F * 0x100, 0x67);
        assert!(!dma.tick(&mut bus));
        assert_eq!(dma.byte, 1);
        assert_eq!(bus.read(u16::from_le_bytes([0, 0xFE])), 0x67);

        // Case 3 finished
        dma.byte = 0x9F;
        bus.write(0x9F * 0x100 + 0x9F, 0x78);
        assert!(dma.tick(&mut bus));
        assert_eq!(bus.read(u16::from_le_bytes([0x9F, 0xFE])), 0x78);
    }
}
