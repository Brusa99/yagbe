// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::collections::HashMap;

use eframe::egui;

use crate::bus::joypad::JoypadButton;

pub struct InputMapper {
    bindings: HashMap<egui::Key, JoypadButton>,
}

impl InputMapper {
    pub fn new() -> InputMapper {
        let mut bindings = HashMap::new();

        bindings.insert(egui::Key::Z, JoypadButton::B);
        bindings.insert(egui::Key::X, JoypadButton::A);
        bindings.insert(egui::Key::ShiftRight, JoypadButton::Select);
        bindings.insert(egui::Key::Enter, JoypadButton::Start);
        bindings.insert(egui::Key::ArrowUp, JoypadButton::Up);
        bindings.insert(egui::Key::ArrowDown, JoypadButton::Down);
        bindings.insert(egui::Key::ArrowLeft, JoypadButton::Left);
        bindings.insert(egui::Key::ArrowRight, JoypadButton::Right);

        InputMapper { bindings }
    }

    /// Scan current frame input state for pressed or released keys
    pub fn process_input(&self, input: &egui::InputState) -> Vec<(&JoypadButton, bool)> {
        let mut keys = Vec::with_capacity(self.bindings.len());

        for (&key, button) in &self.bindings {
            if input.key_pressed(key) {
                keys.push((button, true));
            } else if input.key_released(key) {
                keys.push((button, false))
            }
        }

        keys
    }
}
