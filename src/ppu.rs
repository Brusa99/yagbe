// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

mod fetcher;
mod oam;

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

use crate::bus::lcd::Lcd;
use fetcher::{Palette, PixelFetcher};
use oam::OamEntry;

const LINES_PER_FRAME: u8 = 154;
const OAM_TICKS: u32 = 80;
const TICKS_PER_LINE: u32 = 456;
pub const YRES: usize = 144;
pub const XRES: usize = 160;

#[derive(Debug, PartialEq, Eq)]
pub enum PpuMode {
    HBlank,
    VBlank,
    OamScan,
    Drawing,
}

#[derive(Serialize, Deserialize)]
pub struct Ppu {
    #[serde(with = "serde_bytes")]
    vram: [u8; 0x2000],

    #[serde(with = "BigArray")]
    oam_ram: [OamEntry; 40],

    fetcher: PixelFetcher,
    current_frame: u32,
    window_line_counter: usize,
    line_ticks: u32,

    // Oam scan variables
    oam_buffer: VecDeque<OamEntry>,

    #[serde(skip)]
    pub emu_should_redraw: bool,
}

impl Ppu {
    pub fn new() -> Ppu {
        let oam_entry = OamEntry::new(0, 0, 0, 0);
        let fetcher = PixelFetcher::new(0);
        let oam_buffer = VecDeque::with_capacity(10);
        Ppu {
            oam_ram: [oam_entry; 40],
            vram: [0; 0x2000],
            fetcher,
            current_frame: 0,
            window_line_counter: 0,
            line_ticks: 0,
            oam_buffer,
            emu_should_redraw: false,
        }
    }

    pub fn oam_read(&self, address: u16) -> u8 {
        let address = address - 0xFE00;
        let oam_address = (address / 4) as usize;
        let oam_byte = (address % 4) as usize;

        self.oam_ram[oam_address][oam_byte]
    }

    pub fn oam_write(&mut self, address: u16, value: u8) {
        let address = address - 0xFE00;
        let oam_address = (address / 4) as usize;
        let oam_byte = (address % 4) as usize;

        self.oam_ram[oam_address][oam_byte] = value;
    }

    pub fn vram_read(&self, address: u16) -> u8 {
        self.vram[(address - 0x8000) as usize]
    }

    pub fn vram_write(&mut self, address: u16, value: u8) {
        self.vram[(address - 0x8000) as usize] = value;
    }

    /// Execute a PPU tick.
    ///
    /// Returns two booleans:
    /// - If the first is true the PPU is requesting a VBlank interrupt.
    /// - If the second one is true, the LCD is requesting a STAT interrupt.
    pub fn tick(&mut self, lcd: &mut Lcd) -> (bool, bool) {
        self.line_ticks += 1;
        match lcd.get_mode() {
            PpuMode::OamScan => self.tick_oam_scan(lcd),
            PpuMode::Drawing => self.tick_drawing(lcd),
            PpuMode::VBlank => self.tick_vblank(lcd),
            PpuMode::HBlank => self.tick_hblank(lcd),
        }
    }

    fn tick_oam_scan(&mut self, lcd: &mut Lcd) -> (bool, bool) {
        // Each object takes two dots to process
        if self.line_ticks.is_multiple_of(2) {
            let obj = self.oam_ram[(self.line_ticks / 2 - 1) as usize];

            let obj_size = match lcd.get_lcdc_obj_size() {
                true => 16,
                false => 8,
            };
            // Check if in current scanline
            if obj.y <= lcd.ly + 16 && obj.y + obj_size > lcd.ly + 16 {
                // Only 10 objects per scanline
                if self.oam_buffer.len() < 10 {
                    self.oam_buffer.push_back(obj);
                }
            }
        }

        if self.line_ticks >= OAM_TICKS {
            lcd.set_mode(PpuMode::Drawing);
            self.fetcher = PixelFetcher::new(lcd.scx % 8); // Reset the FIFO
        }

        (false, false)
    }

    fn tick_drawing(&mut self, lcd: &mut Lcd) -> (bool, bool) {
        // When reaching the windows the fetcher is reset and starts using window mode
        if !self.fetcher.window_mode && self.fetcher.is_on_window(lcd) {
            self.fetcher.activate_window_mode()
        }

        if lcd.get_lcdc_obj_enable()
            && !self.fetcher.obj_mode
            && self.fetcher.is_on_object(&self.oam_buffer)
        {
            self.fetcher.activate_obj_mode(&mut self.oam_buffer);
        }

        if self.fetcher.obj_mode {
            self.fetcher
                .obj_step(self.window_line_counter, lcd, &self.vram);
        } else {
            self.fetcher
                .bg_step(self.window_line_counter, lcd, &self.vram);
        }

        // Process FIFOs
        // pixels won’t be pushed to the LCD if there is nothing in the background FIFO
        if !self.fetcher.obj_mode && !self.fetcher.bg_fifo_is_empty() {
            let priority_pixel = match self.fetcher.pop() {
                (Some(obj_pixel), Some(bg_pixel)) => {
                    // When both a bg pixel and obj px we have to decide which pixel to transfer
                    if obj_pixel.color == 0 {
                        // transparent objects always lose
                        Some(bg_pixel)
                    } else if bg_pixel.color == 0 {
                        // white background loses to opaque pixel
                        Some(obj_pixel)
                    } else if !obj_pixel // other cases are decided by the object priority bit
                        .bg_priority
                        .expect("obj pixel always have priority")
                    {
                        Some(obj_pixel)
                    } else {
                        Some(bg_pixel)
                    }
                }
                (None, Some(bg_pixel)) => Some(bg_pixel),
                (_, None) => None, // reachable only when there are bg pixels to discard
            };

            if let Some(pixel) = priority_pixel {
                // Get palette
                let color = match pixel.palette {
                    Palette::Background => match lcd.get_lcdc_bg_enable() {
                        true => lcd.bg_colors[pixel.color as usize],
                        false => lcd.bg_colors[0],
                    },
                    Palette::Obp0 => lcd.obp0_colors[pixel.color as usize],
                    Palette::Obp1 => lcd.obp1_colors[pixel.color as usize],
                };

                // Push to lcd screen
                let idx = (lcd.ly as usize) * XRES + self.fetcher.sent_pixels;
                lcd.screen_buffer[idx] = color;
                self.fetcher.sent_pixels += 1;
            }
        }

        // Mode 3 (drawing) length is variable and depends on the pushed pixels
        if self.fetcher.sent_pixels >= XRES {
            // Advance to next mode
            lcd.set_mode(PpuMode::HBlank);

            if self.fetcher.window_mode {
                self.window_line_counter += 1;
            }

            if lcd.get_lcds_hblank_interrupt() {
                return (false, true);
            }
        }
        (false, false)
    }

    /// HBlank tick. Can throw both VBlank and LCD STAT interrupts.
    fn tick_hblank(&mut self, lcd: &mut Lcd) -> (bool, bool) {
        let mut lcd_interrupt = false;
        let mut vblank_interrupt = false;

        if self.line_ticks >= TICKS_PER_LINE {
            self.line_ticks = 0;
            lcd_interrupt = lcd.increment_ly();

            if lcd.ly >= (YRES as u8) {
                lcd.set_mode(PpuMode::VBlank);
                vblank_interrupt = true;
                self.current_frame += 1;
                self.emu_should_redraw = true;
                self.window_line_counter = 0;

                // If LCD Status register can request HBlank interrupts, request it.
                if lcd.get_lcds_hblank_interrupt() {
                    lcd_interrupt = true;
                }
            } else {
                lcd.set_mode(PpuMode::OamScan);
                self.oam_buffer.clear();
            }
        }
        (vblank_interrupt, lcd_interrupt)
    }

    /// VBlank tick. Can throw a STAT interrupt.
    fn tick_vblank(&mut self, lcd: &mut Lcd) -> (bool, bool) {
        let mut lcd_interrupt = false;
        if self.line_ticks >= TICKS_PER_LINE {
            lcd_interrupt = lcd.increment_ly();

            if lcd.ly >= LINES_PER_FRAME {
                lcd.set_mode(PpuMode::OamScan);
                self.oam_buffer.clear();
                lcd.ly = 0;
            }

            self.line_ticks = 0;
        }
        (false, lcd_interrupt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Ppu, Lcd) {
        (Ppu::new(), Lcd::new())
    }

    #[test]
    fn test_vram_read() {
        let (mut ppu, _) = setup();
        ppu.vram[50] = 0xAA;
        assert_eq!(ppu.vram_read(0x8000 + 50), 0xAA);
    }

    #[test]
    fn test_vram_write() {
        let (mut ppu, _) = setup();
        ppu.vram_write(0x8000 + 200, 0xBB);
        assert_eq!(ppu.vram[200], 0xBB);
    }

    #[test]
    fn test_oam_read() {
        let (mut ppu, _) = setup();
        ppu.oam_ram[6] = OamEntry::new(0x0A, 0x1B, 0x2C, 0x3D);

        assert_eq!(ppu.oam_read(0xFE00 + (6 * 4)), 0x0A);
        assert_eq!(ppu.oam_read(0xFE00 + (6 * 4) + 1), 0x1B);
        assert_eq!(ppu.oam_read(0xFE00 + (6 * 4) + 2), 0x2C);
        assert_eq!(ppu.oam_read(0xFE00 + (6 * 4) + 3), 0x3D);
    }

    #[test]
    fn test_oam_write() {
        let (mut ppu, _) = setup();
        ppu.oam_write(0xFE00 + (6 * 4), 0x0A);
        ppu.oam_write(0xFE00 + (6 * 4) + 1, 0x1B);
        ppu.oam_write(0xFE00 + (6 * 4) + 2, 0x2C);
        ppu.oam_write(0xFE00 + (6 * 4) + 3, 0x3D);

        let oam_entry = ppu.oam_ram[6];
        debug_assert_eq!(oam_entry[0], 0x0A);
        debug_assert_eq!(oam_entry[1], 0x1B);
        debug_assert_eq!(oam_entry[2], 0x2C);
        debug_assert_eq!(oam_entry[3], 0x3D);
    }

    #[test]
    fn test_tick_hblank() {
        let (mut ppu, mut lcd) = setup();
        lcd.set_mode(PpuMode::HBlank);

        // Case 1: not enough line ticks
        ppu.line_ticks = 10;
        assert_eq!(ppu.tick_hblank(&mut lcd), (false, false));
        assert_eq!(lcd.get_mode(), PpuMode::HBlank);

        // Case 2: enough line ticks, lcd.ly != lcd.lyc, lcd.ly < YRES
        ppu.line_ticks = TICKS_PER_LINE;
        assert_eq!(ppu.tick_hblank(&mut lcd), (false, false));
        assert_eq!(lcd.get_mode(), PpuMode::OamScan);

        // Case 3: enough line ticks, lcd.ly == lcd.lyc, lcd.ly < YRES, cannot req STAT int
        ppu.line_ticks = TICKS_PER_LINE;
        lcd.ly = u8::MAX; // lyc is 0, this gets incremented so it returns to 0, which is < YRES
        assert_eq!(ppu.tick_hblank(&mut lcd), (false, false));
        assert_eq!(lcd.get_mode(), PpuMode::OamScan); // not changed

        // Case 4: enough line ticks, lcd.ly != lcd.lyc, lcd.ly == YRES, cannot req hblank int
        ppu.line_ticks = TICKS_PER_LINE;
        lcd.ly = YRES as u8;
        assert_eq!(ppu.tick_hblank(&mut lcd), (true, false));
        assert_eq!(lcd.get_mode(), PpuMode::VBlank);
    }

    #[test]
    fn test_tick_vblank() {
        let (mut ppu, mut lcd) = setup();
        lcd.set_mode(PpuMode::VBlank);

        // Case 1: not enough line ticks
        ppu.line_ticks = 10;
        assert_eq!(ppu.tick_vblank(&mut lcd), (false, false));
        assert_eq!(lcd.get_mode(), PpuMode::VBlank);

        // Case 2: enough line ticks, lcd.ly != lcd.lyc, lcd.ly < LINES_PER_FRAME
        ppu.line_ticks = TICKS_PER_LINE;
        assert_eq!(ppu.tick_vblank(&mut lcd), (false, false));
        assert_eq!(ppu.line_ticks, 0);
        assert_eq!(lcd.get_mode(), PpuMode::VBlank);

        // Case 2: enough line ticks, lcd.ly != lcd.lyc, lcd.ly < LINES_PER_FRAME
        ppu.line_ticks = TICKS_PER_LINE;
        lcd.ly = LINES_PER_FRAME;
        assert_eq!(ppu.tick_vblank(&mut lcd), (false, false));
        assert_eq!(ppu.line_ticks, 0);
        assert_eq!(lcd.get_mode(), PpuMode::OamScan);
        assert_eq!(lcd.ly, 0);
    }

    #[test]
    fn test_serialization() {
        let mut ppu = Ppu::new();
        ppu.vram[5] = 1;
        ppu.oam_ram[2].x = 2;
        ppu.fetcher.sent_pixels = 100;
        ppu.current_frame = 10;
        ppu.oam_buffer.push_back(OamEntry::new(1, 1, 1, 1));
        ppu.oam_buffer.push_back(OamEntry::new(1, 1, 1, 1));
        ppu.emu_should_redraw = true;

        let serialized = rmp_serde::to_vec(&ppu).unwrap();
        let deserialized: Ppu = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(ppu.vram[5], deserialized.vram[5]);
        assert_eq!(ppu.oam_ram[2].x, deserialized.oam_ram[2].x);
        assert_eq!(ppu.fetcher.sent_pixels, deserialized.fetcher.sent_pixels);
        assert_eq!(ppu.current_frame, deserialized.current_frame);
        assert_eq!(ppu.oam_buffer[1].x, deserialized.oam_buffer[1].x);
        assert!(!deserialized.emu_should_redraw);
    }
}
