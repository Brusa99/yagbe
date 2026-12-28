// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::apu::AudioOutput;
use crate::emulator::{Emulator, XRES, YRES};
use crate::input::InputMapper;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use eframe::egui;

const BUTTON_SIZE: f32 = 24.0;
const GB_FRAME_DURATION: Duration = Duration::from_micros(16_742);
const AUDIO_VOLUME_STORAGE_KEY: &str = "audio_volume";

pub struct EmulatorApp {
    emulator: Option<Emulator>,
    input_handler: InputMapper,
    lcd_texture: egui::TextureHandle,
    _audio_stream: Option<cpal::Stream>,
    audio_output: Arc<AudioOutput>,

    // Options
    save_dir: Option<PathBuf>,
    autosave: bool,
    opt_skip_stop: bool,
    emulation_speed: u32, // in hundredths: 100 means 1x, 125 means 1.25x

    // Cache
    volume: u8,
    target_frame_time: Duration,
    frame_time_accumulator: Duration,
    file_dialog_time: Option<Duration>,
    last_logic_time: Instant,
}

impl EmulatorApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        mut emulator: Option<Emulator>,
        emulation_speed: u32,
    ) -> EmulatorApp {
        let lcd_texture = {
            let white_screen = vec![egui::Color32::WHITE; XRES * YRES];
            let image = egui::ColorImage::new([XRES, YRES], white_screen);
            let texture_options = egui::TextureOptions::NEAREST;
            cc.egui_ctx
                .load_texture("Gameboy screen", image, texture_options)
        };

        let target_frame_time = GB_FRAME_DURATION / emulation_speed * 100;
        let volume = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, AUDIO_VOLUME_STORAGE_KEY))
            .unwrap_or(100u8);

        let audio_output = Arc::new(AudioOutput::new());
        audio_output.set_emulation_speed(emulation_speed);
        audio_output.set_volume((volume as f32) / 100.0);
        if let Some(ref mut emu) = emulator {
            emu.set_audio_output(Arc::clone(&audio_output));
        }

        let audio_stream = (|| -> Option<cpal::Stream> {
            let host = cpal::default_host();
            let device = host.default_output_device()?;
            let config = device
                .default_output_config()
                .map_err(|err| {
                    eprintln!("Failed to get audio device output config: {err}");
                })
                .ok()?;

            let channels = config.channels() as usize;
            let sample_rate = config.sample_rate() as f32;
            let callback_output = Arc::clone(&audio_output);
            let mut previous_sample = (0.0, 0.0);
            let mut next_sample = (0.0, 0.0);
            let mut sample_phase = 0.0f32;

            let stream = device
                .build_output_stream(
                    config.into(),
                    move |data: &mut [f32], _| {
                        let source_rate =
                            32_768.0 * (callback_output.emulation_speed() as f32) / 100.0;
                        let source_samples_per_output_sample = source_rate / sample_rate;

                        // Linear resampling
                        for frame in data.chunks_mut(channels) {
                            while sample_phase >= 1.0 {
                                previous_sample = next_sample;
                                next_sample = callback_output.pop().unwrap_or(previous_sample);
                                sample_phase -= 1.0;
                            }

                            let left = previous_sample.0
                                + (next_sample.0 - previous_sample.0) * sample_phase;
                            let right = previous_sample.1
                                + (next_sample.1 - previous_sample.1) * sample_phase;
                            sample_phase += source_samples_per_output_sample;

                            frame.fill(0.0);
                            let volume = callback_output.volume();
                            if channels >= 2 {
                                frame[0] = left * volume;
                                frame[1] = right * volume;
                            } else {
                                frame[0] = (left + right) * volume / 2.0;
                            }
                        }
                    },
                    |err| eprintln!("Audio error: {err}"),
                    None,
                )
                .map_err(|err| eprintln!("Failed to build audio stream: {err}"))
                .ok()?;

            if let Err(err) = stream.play() {
                eprintln!("Failed to start audio stream: {err}");
            };

            Some(stream)
        })();

        EmulatorApp {
            emulator,
            input_handler: InputMapper::new(),
            lcd_texture,
            _audio_stream: audio_stream,
            audio_output,
            save_dir: None,
            autosave: false,
            opt_skip_stop: true,
            emulation_speed,
            volume,
            target_frame_time,
            frame_time_accumulator: Duration::ZERO,
            file_dialog_time: None,
            last_logic_time: Instant::now(),
        }
    }

    /// Get the emulator LCD or white screen
    fn get_lcd_image(&self) -> egui::ColorImage {
        match self.emulator.as_ref() {
            Some(emulator) => {
                let pixels: Vec<egui::Color32> = emulator
                    .get_screen_buffer()
                    .iter()
                    .map(|&pixel| {
                        let [a, r, g, b] = pixel.to_be_bytes();
                        egui::Color32::from_rgba_premultiplied(r, g, b, a)
                    })
                    .collect();

                egui::ColorImage::new([XRES, YRES], pixels)
            }
            None => egui::ColorImage::filled([XRES, YRES], egui::Color32::WHITE),
        }
    }
}

impl eframe::App for EmulatorApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let elapsed = self.last_logic_time.elapsed();
        self.last_logic_time = Instant::now();

        if let Some(emulator) = self.emulator.as_mut() {
            // Process Joypad input
            let joypad_inputs = ctx.input(|i| self.input_handler.process_input(i));
            for (key, pressed) in joypad_inputs {
                emulator.process_input(key, pressed);

                // Pressing a key while in stopped mode resumes normal activity
                emulator.resume();
            }

            // Advance based on elapsed wall time
            let frames_due = frames_due(
                &mut self.frame_time_accumulator,
                elapsed,
                self.target_frame_time,
                self.file_dialog_time.take().unwrap_or(Duration::ZERO),
            );
            for _ in 0..frames_due {
                while !emulator.has_new_frame() && !emulator.is_stopped() {
                    emulator.step();
                }

                // Auto resume from stop if option is enabled
                if self.opt_skip_stop && emulator.is_stopped() {
                    eprintln!("Auto resuming");
                    emulator.resume();
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Update
        let image = self.get_lcd_image();
        let texture_options = egui::TextureOptions::NEAREST;
        self.lcd_texture.set(image, texture_options);

        // Top Bar
        ui.horizontal(|ui| {
            ui.spacing_mut().interact_size.y = BUTTON_SIZE;

            // ROM
            if ui.button("Load ROM").clicked() {
                let file_dialog_time_start = Instant::now();
                let selected = rfd::FileDialog::new()
                    .add_filter("GameBoy ROM (.gb)", &["gb"])
                    .add_filter("All files", &["*"])
                    .pick_file();
                self.file_dialog_time = Some(file_dialog_time_start.elapsed());

                if let Some(file) = selected {
                    match Emulator::build(&file) {
                        Ok(mut emulator) => {
                            emulator.set_audio_output(Arc::clone(&self.audio_output));
                            self.emulator = Some(emulator);

                            // Default save_dir to ROM file parent
                            // TODO: make save directory default configurable
                            self.save_dir = Some(PathBuf::from(
                                file.parent().expect("ROM file should not be in root (/)"),
                            ));
                        }
                        Err(err) => eprintln!("Failed to initialize emulator: {}", err),
                    };
                }
            }

            // Save/Load
            ui.menu_button("State", |ui| {
                ui.checkbox(&mut self.autosave, "Autosave");

                if ui.button("Quick save").clicked() {
                    self.save_state();
                    ui.close();
                }

                if ui.button("Quick load").clicked() {
                    self.load_state();
                    ui.close();
                }
            });

            // Speed
            let prev_speed = self.emulation_speed;
            egui::ComboBox::from_id_salt("speed_dropdown")
                .selected_text(format!("Speed: {}x", (self.emulation_speed as f32) / 100.0))
                .show_ui(ui, |ui| {
                    ui.spacing_mut().interact_size.y = BUTTON_SIZE;
                    ui.selectable_value(&mut self.emulation_speed, 100, "1x");
                    ui.selectable_value(&mut self.emulation_speed, 125, "1.25x");
                    ui.selectable_value(&mut self.emulation_speed, 150, "1.5x");
                    ui.selectable_value(&mut self.emulation_speed, 200, "2x");
                });
            if self.emulation_speed != prev_speed {
                self.target_frame_time = GB_FRAME_DURATION / self.emulation_speed * 100;
                self.audio_output.set_emulation_speed(self.emulation_speed);
            }

            // Audio
            let old_volume = self.volume;
            ui.add(egui::Slider::new(&mut self.volume, 0..=100).text("Volume"));
            if self.volume != old_volume {
                self.audio_output.set_volume((self.volume as f32) / 100.0);
            }
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add(egui::Image::new(&self.lcd_texture).shrink_to_fit());
        });

        // Request repaint continuously to smooth animation
        if self.emulator.is_some() {
            ui.ctx().request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, AUDIO_VOLUME_STORAGE_KEY, &self.volume);

        if self.autosave {
            self.save_state();
        }
    }
}

impl EmulatorApp {
    fn save_state(&self) {
        if let Some(save_dir) = self.save_dir.as_ref() {
            let path = save_dir.join("autosave.gbs");
            let res = || -> Result<(), Box<dyn Error>> {
                let bytes = rmp_serde::to_vec(&self.emulator)?;
                std::fs::write(&path, bytes)?;
                Ok(())
            };

            match res() {
                Err(err) => eprintln!("Error writing to file {}: {}", path.display(), err),
                Ok(_) => println!("Saved state to {}", path.display()),
            }
        } else {
            eprintln!("Nowhere to save");
        }
    }

    fn load_state(&mut self) {
        if let Some(save_dir) = self.save_dir.as_ref() {
            let path = save_dir.join("autosave.gbs");
            let res = || -> Result<Emulator, Box<dyn Error>> {
                let bytes = std::fs::read(&path)?;
                let emulator = rmp_serde::from_slice(&bytes)?;
                Ok(emulator)
            };

            match res() {
                Err(err) => eprintln!("Error reading file {}: {}", path.display(), err),
                Ok(mut emulator) => {
                    emulator.set_audio_output(Arc::clone(&self.audio_output));
                    self.emulator = Some(emulator);
                    println!("Loaded state from {}", path.display())
                }
            }
        } else {
            eprintln!("No load directory set. Hint: load a ROM first.");
        }
    }
}

fn frames_due(
    accumulator: &mut Duration,
    elapsed: Duration,
    frame_time: Duration,
    ignore_time: Duration,
) -> usize {
    *accumulator += elapsed - ignore_time;
    let mut frames = 0;
    while *accumulator >= frame_time {
        *accumulator -= frame_time;
        frames += 1;
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_scheduler_catches_up_for_multiple_frames() {
        let mut accumulator = Duration::ZERO;
        let frame_time = Duration::from_millis(2);

        assert_eq!(
            frames_due(
                &mut accumulator,
                Duration::from_millis(16),
                frame_time,
                Duration::ZERO
            ),
            8
        );
        assert_eq!(accumulator, Duration::ZERO);
    }

    #[test]
    fn frame_scheduler_preserves_partial_frame_time() {
        let mut accumulator = Duration::ZERO;
        let frame_time = Duration::from_millis(10);

        assert_eq!(
            frames_due(
                &mut accumulator,
                Duration::from_millis(15),
                frame_time,
                Duration::ZERO
            ),
            1
        );
        assert_eq!(accumulator, Duration::from_millis(5));
        assert_eq!(
            frames_due(
                &mut accumulator,
                Duration::from_millis(5),
                frame_time,
                Duration::ZERO
            ),
            1
        );
        assert_eq!(accumulator, Duration::ZERO);
    }

    #[test]
    fn frame_scheduler_doesnt_count_ignore_time() {
        let mut accumulator = Duration::ZERO;
        let frame_time = Duration::from_millis(10);

        assert_eq!(
            frames_due(
                &mut accumulator,
                Duration::from_millis(15),
                frame_time,
                Duration::from_millis(10)
            ),
            0
        );
        assert_eq!(accumulator, Duration::from_millis(5));
    }
}
