// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::error::Error;
use std::fmt;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::apu::AudioOutput;
use crate::bus::Bus;
use crate::bus::joypad::JoypadButton;
use crate::cart::Cartridge;
use crate::cpu::Cpu;

pub use crate::ppu::{XRES, YRES};

pub type Cycles = u8;

#[derive(Serialize, Deserialize)]
pub struct Emulator {
    cpu: Cpu,
    bus: Bus,
}

impl Emulator {
    pub fn build(rom_file_path: &Path) -> Result<Emulator, Box<dyn Error>> {
        let cart = Cartridge::load(rom_file_path)?;
        cart.header.display_info(false);

        // Init Bus and Cpu
        let bus = Bus::new(cart);
        let cpu = Cpu::new();

        Ok(Emulator { cpu, bus })
    }

    pub fn step(&mut self) {
        if !self.cpu.halted {
            self.cpu.read_op(&mut self.bus);
            let data = self.cpu.fetch_data(&mut self.bus);
            self.cpu.exec(&mut self.bus, data);

            self.cpu.ei_delay();
        } else {
            self.bus.tick(1);
        }

        // Interrupt handling
        if self.cpu.has_pending_interrupts(&self.bus) {
            self.cpu.halted = false;
            if self.cpu.ime {
                self.cpu.service_interrupt(&mut self.bus);
            }
        }
    }

    /// Check if the emulator has pushed a new frame to LCD since last check
    pub fn has_new_frame(&mut self) -> bool {
        if self.bus.ppu.emu_should_redraw {
            self.bus.ppu.emu_should_redraw = false;
            return true;
        }
        false
    }

    pub fn get_screen_buffer(&self) -> &[u32] {
        &self.bus.lcd.screen_buffer
    }

    /// Set the APU output
    pub fn set_audio_output(&mut self, output: Arc<AudioOutput>) {
        self.bus.apu.audio_output = Some(output);
    }

    pub fn process_input(&mut self, key: &JoypadButton, pressed: bool) {
        self.bus.joypad.process_input(key, pressed)
    }

    pub fn is_stopped(&self) -> bool {
        self.cpu.stopped
    }

    pub fn resume(&mut self) {
        self.cpu.stopped = false;
    }
}

impl fmt::Display for Emulator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} PCMEM:{:02X},{:02X},{:02X},{:02X}",
            self.cpu.regs,
            self.bus.read(self.cpu.regs.pc),
            self.bus.read(self.cpu.regs.pc + 1),
            self.bus.read(self.cpu.regs.pc + 2),
            self.bus.read(self.cpu.regs.pc + 3),
        )
    }
}
