// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::collections::VecDeque;

use super::oam::OamEntry;
use crate::bus::lcd::Lcd;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Pixel {
    pub color: u8,
    pub palette: Palette,
    // sprite_priority: u8, CGB only
    pub bg_priority: Option<bool>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Palette {
    Background,
    Obp0,
    Obp1,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum FetcherState {
    Tile,
    DataLow,
    DataHigh,
    Sleep,
    Push,
}

#[derive(Serialize, Deserialize)]
pub struct PixelFetcher {
    bg_fifo: VecDeque<Pixel>,
    pub state: FetcherState,
    half_dot: bool,

    // Fetched data
    tile_idx: usize,
    tile_low: u8,
    tile_high: u8,

    // Objects
    pub obj_mode: bool,
    obj_fifo: VecDeque<Pixel>,
    obj: Option<OamEntry>,
    obj_state: FetcherState,
    obj_tile: u8,
    obj_low: u8,
    obj_high: u8,

    // Rendering state
    fetcher_x: usize,
    pub window_mode: bool,
    pub pixels_to_discard: u8,
    pub discarded_pixels: u8,
    pub sent_pixels: usize,
}

impl PixelFetcher {
    pub fn new(pixels_to_discard: u8) -> PixelFetcher {
        PixelFetcher {
            bg_fifo: VecDeque::with_capacity(8),
            state: FetcherState::Tile,
            half_dot: false, // start true so the first step doesn't compute
            tile_idx: 0,
            tile_low: 0,
            tile_high: 0,
            obj_mode: false,
            obj_fifo: VecDeque::with_capacity(8),
            obj: None,
            obj_state: FetcherState::DataLow,
            obj_tile: 0,
            obj_low: 0,
            obj_high: 0,
            fetcher_x: 0,
            window_mode: false,
            pixels_to_discard,
            discarded_pixels: 0,
            sent_pixels: 0,
        }
    }

    /// Check if the next pixel to be outputted is inside the window
    pub fn is_on_window(&self, lcd: &Lcd) -> bool {
        self.sent_pixels >= lcd.wx.saturating_sub(7) as usize // not sure about flooring to 0
            && lcd.get_lcdc_window_enable()
            && lcd.ly >= lcd.wy
    }

    /// Check if there are objects in the current coordinate.
    /// Sets the first as current object to process.
    pub fn is_on_object(&self, objects: &VecDeque<OamEntry>) -> bool {
        // since the obj is in the buffer we know that the y coordinate intersects
        // so we just have to check the objects x
        for obj in objects {
            if obj.x == (self.sent_pixels + 8) as u8 {
                return true;
            }
        }
        false
    }

    /// Stop processing the background tiles and process window tiles
    pub fn activate_window_mode(&mut self) {
        self.bg_fifo.clear();
        self.state = FetcherState::Tile;
        self.window_mode = true;
        self.fetcher_x = 0;
    }

    /// Set obj_mode to true
    pub fn activate_obj_mode(&mut self, objects: &mut VecDeque<OamEntry>) {
        self.obj_mode = true;
        self.obj_state = FetcherState::Tile;

        // Select object to render
        let idx = objects
            .iter()
            .enumerate()
            .find(|(_, obj)| obj.x == (self.sent_pixels + 8) as u8)
            .map(|(i, _)| i);

        self.obj = idx.and_then(|i| objects.remove(i));
    }

    /// Steps to fetch and push background/window pixels to the FIFO
    ///
    /// A tile is 8x8 pixels with 2bits per pixel, so a tile uses 128 bits = 16 bytes.
    /// The tile is stored row by row, each row (line) uses 2 bytes.
    /// Pixels are not contiguous! Each pixel is given by the same bit across the two lines.
    ///
    /// The fetcher works concurrently with the PPU, so the fetching is divided in 5 steps.
    /// Each step requires 2 cycles.
    /// 1. Get tile ID
    /// 2. Fetch the low bytes of the tile row.
    /// 3. Fetch the high bytes of the tile row.
    /// 4. Idle. To sync up with the PPU.
    /// 5. Push pixels to the FIFO. Combining data from steps 2 and 3.
    pub fn bg_step(&mut self, window_line_counter: usize, lcd: &Lcd, vram: &[u8]) {
        // Simulate half step
        self.half_dot = !self.half_dot;
        if self.half_dot {
            return;
        }

        // Only compute on the full step
        match self.state {
            FetcherState::Tile => {
                let (tilemap_address, tile_x, tile_y) = if self.window_mode {
                    (
                        match lcd.get_lcdc_tilemap_area() {
                            true => 0x9C00,
                            false => 0x9800,
                        },
                        self.fetcher_x,
                        window_line_counter / 8,
                    )
                } else {
                    (
                        match lcd.get_lcdc_bg_tile_data_area() {
                            true => 0x9C00,
                            false => 0x9800,
                        },
                        ((lcd.scx / 8).wrapping_add(self.fetcher_x as u8) & 0x1F) as usize,
                        (lcd.ly.wrapping_add(lcd.scy) as usize) / 8,
                    )
                };

                self.tile_idx = vram[tilemap_address - 0x8000 + tile_x + tile_y * 32] as usize;
                self.state = FetcherState::DataLow;
            }
            FetcherState::DataLow => {
                let row = match self.window_mode {
                    true => window_line_counter % 8,
                    false => (lcd.ly.wrapping_add(lcd.scy) % 8) as usize,
                };

                self.tile_low = vram[self.calculate_tiledata_address(lcd) - 0x8000 + row * 2];
                self.state = FetcherState::DataHigh;
            }
            FetcherState::DataHigh => {
                let row = match self.window_mode {
                    true => window_line_counter % 8,
                    false => (lcd.ly.wrapping_add(lcd.scy) % 8) as usize,
                };

                self.tile_high = vram[self.calculate_tiledata_address(lcd) - 0x8000 + row * 2 + 1];
                self.state = FetcherState::Sleep;
            }
            FetcherState::Sleep => {
                self.state = FetcherState::Push;
            }
            FetcherState::Push => {
                // Only push if the queue is empty
                if self.bg_fifo.is_empty() {
                    for bit in (0..=7).rev() {
                        let hi = (self.tile_high >> bit) & 1;
                        let lo = (self.tile_low >> bit) & 1;

                        self.bg_fifo.push_back(Pixel {
                            color: hi << 1 | lo,
                            palette: Palette::Background,
                            bg_priority: None,
                        });
                    }
                    self.fetcher_x += 1;
                    self.state = FetcherState::Tile;
                }
                // If push didn't succeed, remain in this state
            }
        }
    }

    /// Steps to fetch and push object pixels to the FIFO
    pub fn obj_step(&mut self, _window_line_counter: usize, lcd: &Lcd, vram: &[u8]) {
        // Simulate half step
        self.half_dot = !self.half_dot;
        if self.half_dot {
            return;
        }

        // Only compute on the full step
        match self.obj_state {
            FetcherState::Sleep => unreachable!("OBJ fetching does not sleep"),
            FetcherState::Tile => {
                let obj = self.obj.as_mut().expect("OBJ must be present for obj_step");

                self.obj_tile = match lcd.get_lcdc_obj_size() {
                    false => obj.tile_idx,
                    true => {
                        // double size case
                        let mut in_top_tile = lcd.ly + 8 < obj.y;
                        if obj.y_flip() {
                            in_top_tile = !in_top_tile;
                        }

                        match in_top_tile {
                            true => obj.tile_idx & 0xFE,
                            false => obj.tile_idx | 0x01,
                        }
                    }
                };

                self.obj_state = FetcherState::DataLow;
            }
            FetcherState::DataLow => {
                let obj = self.obj.as_mut().expect("OBJ must be present for obj_step");
                let mut y = lcd.ly + 16 - obj.y;
                if obj.y_flip() {
                    let height = match lcd.get_lcdc_obj_size() {
                        false => 8,
                        true => 16,
                    };
                    y = height - 1 - y;
                }
                self.obj_low = vram[(self.obj_tile as usize) * 16 + ((y % 8) as usize) * 2];
                self.obj_state = FetcherState::DataHigh;
            }
            FetcherState::DataHigh => {
                // Get hi bit
                let obj = self.obj.as_mut().expect("OBJ must be present for obj_step");
                let mut y = lcd.ly + 16 - obj.y;
                if obj.y_flip() {
                    let height = match lcd.get_lcdc_obj_size() {
                        false => 8,
                        true => 16,
                    };
                    y = height - 1 - y;
                }
                self.obj_high = vram[(self.obj_tile as usize) * 16 + ((y % 8) as usize) * 2 + 1];

                let palette = match obj.dmg_palette() {
                    false => Palette::Obp0,
                    true => Palette::Obp1,
                };

                // Push to FIFO
                for i in 0..=7 {
                    // reverse the loop if object is x_flipped
                    let bit = match obj.x_flip() {
                        true => i,
                        false => 7 - i,
                    };

                    let hi = (self.obj_high >> bit) & 1;
                    let lo = (self.obj_low >> bit) & 1;

                    let pixel = Pixel {
                        color: hi << 1 | lo,
                        palette,
                        bg_priority: Some(obj.priority()),
                    };

                    // new object pixels may overwrite iff current is transparent
                    if let Some(current) = self.obj_fifo.get(i) {
                        if current.color == 0 {
                            self.obj_fifo[i] = pixel;
                        }
                    } else {
                        self.obj_fifo.push_back(pixel);
                    }
                }

                // End OBJ mode
                self.obj_mode = false;
                self.obj_state = FetcherState::Tile;
            }
            FetcherState::Push => unreachable!("OBJ push to FIFO during Data High step"),
        }
    }

    /// Addressing mode is given by LCDC.4
    fn calculate_tiledata_address(&self, lcd: &Lcd) -> usize {
        if lcd.get_lcdc_bgw_data_area() {
            // unsigned mode
            0x8000 + self.tile_idx * 16
        } else {
            // signed mode
            (0x9000 + (self.tile_idx as u8 as i8 as i32) * 16) as usize
        }
    }

    /// Pop pixels from both FIFOs.
    /// Returns the OBJ pixel and the background pixel.
    /// Discards the first background pixels, returning None.
    pub fn pop(&mut self) -> (Option<Pixel>, Option<Pixel>) {
        let obj_pixel = self.obj_fifo.pop_front();
        let bg_pixel = if let Some(pixel) = self.bg_fifo.pop_front() {
            // The first SCX % 8 background pixels of the scanline are discarded
            if self.discarded_pixels < self.pixels_to_discard && !self.window_mode {
                self.discarded_pixels += 1;
                None
            } else {
                Some(pixel)
            }
        } else {
            None
        };
        (obj_pixel, bg_pixel)
    }

    /// Check if background fifo is empty
    pub fn bg_fifo_is_empty(&self) -> bool {
        self.bg_fifo.is_empty()
    }
}
