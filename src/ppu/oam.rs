// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::ops::{Index, IndexMut};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct OamEntry {
    pub y: u8,
    pub x: u8,
    pub tile_idx: u8,
    pub flags: u8,
}

impl OamEntry {
    pub fn new(y: u8, x: u8, tile_idx: u8, flags: u8) -> OamEntry {
        OamEntry {
            y,
            x,
            tile_idx,
            flags,
        }
    }

    /// Get bit 7 of flags byte: priority
    pub fn priority(&self) -> bool {
        ((self.flags >> 7) & 1) == 1
    }

    /// Get bit 6 of flags byte: Y flip
    pub fn y_flip(&self) -> bool {
        ((self.flags >> 6) & 1) == 1
    }

    /// Get bit 5 of flags byte: X flip
    pub fn x_flip(&self) -> bool {
        ((self.flags >> 5) & 1) == 1
    }

    /// Get bit 4 of flags byte: DMG palette
    pub fn dmg_palette(&self) -> bool {
        ((self.flags >> 4) & 1) == 1
    }
}

impl Index<usize> for OamEntry {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.y,
            1 => &self.x,
            2 => &self.tile_idx,
            3 => &self.flags,
            _ => panic!("Out of bounds"),
        }
    }
}

impl IndexMut<usize> for OamEntry {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.y,
            1 => &mut self.x,
            2 => &mut self.tile_idx,
            3 => &mut self.flags,
            _ => panic!("Out of bounds"),
        }
    }
}
