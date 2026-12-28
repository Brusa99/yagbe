// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Audio Processing Unit
//! This implementation relies on the timer, NOT on the DIV-APU.
//! This may cause it to behave differently from the hardware.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

use crate::bus::OPEN_BUS_DATA;

const AUDIO_BUFFER_SIZE: usize = 4096;

pub struct AudioOutput {
    left: [AtomicU32; AUDIO_BUFFER_SIZE],
    right: [AtomicU32; AUDIO_BUFFER_SIZE],
    read_index: AtomicU32,
    write_index: AtomicU32,
    emulation_speed: AtomicU32,
    volume: AtomicU32,
}

impl AudioOutput {
    pub fn new() -> AudioOutput {
        AudioOutput {
            left: [const { AtomicU32::new(0) }; AUDIO_BUFFER_SIZE],
            right: [const { AtomicU32::new(0) }; AUDIO_BUFFER_SIZE],
            read_index: AtomicU32::new(0),
            write_index: AtomicU32::new(0),
            emulation_speed: AtomicU32::new(100),
            volume: AtomicU32::new(1_f32.to_bits()),
        }
    }

    pub fn push(&self, left: f32, right: f32) {
        let write_index = self.write_index.load(Ordering::Relaxed);
        let read_index = self.read_index.load(Ordering::Acquire);
        if write_index.wrapping_sub(read_index) as usize >= AUDIO_BUFFER_SIZE {
            return;
        }

        let index = write_index as usize % AUDIO_BUFFER_SIZE;
        self.left[index].store(left.to_bits(), Ordering::Relaxed);
        self.right[index].store(right.to_bits(), Ordering::Relaxed);
        self.write_index
            .store(write_index.wrapping_add(1), Ordering::Release);
    }

    pub fn pop(&self) -> Option<(f32, f32)> {
        let read_index = self.read_index.load(Ordering::Relaxed);
        let write_index = self.write_index.load(Ordering::Acquire);
        if read_index == write_index {
            return None;
        }

        let index = read_index as usize % AUDIO_BUFFER_SIZE;
        let left = f32::from_bits(self.left[index].load(Ordering::Relaxed));
        let right = f32::from_bits(self.right[index].load(Ordering::Relaxed));
        self.read_index
            .store(read_index.wrapping_add(1), Ordering::Release);
        Some((left, right))
    }

    pub fn set_emulation_speed(&self, speed: u32) {
        self.emulation_speed.store(speed, Ordering::Relaxed);
    }

    pub fn emulation_speed(&self) -> u32 {
        self.emulation_speed.load(Ordering::Relaxed)
    }

    /// Set emulation volume multiplier
    pub fn set_volume(&self, volume: f32) {
        debug_assert!((0.0..=1.0).contains(&volume));
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    /// Get emulation volume multiplier
    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }
}

const CAPACITOR_CHANGE_RATE: f32 = 0.9946383;

enum Channel {
    Channel1,
    Channel2,
    Channel3,
    Channel4,
}

#[derive(Serialize, Deserialize)]
pub struct Apu {
    #[serde(skip)]
    pub audio_output: Option<Arc<AudioOutput>>,

    counter: usize,

    channel1_phase_counter: usize,
    channel1_length_timer: u8,
    channel1_volume: i8,
    channel1_envelope_timer: u8,
    channel1_frequency: u16, // Frequency for samples, loaded from hw registers on trigger
    channel1_sweep_frequency: u16, // Sweep shadow register
    channel1_sweep_pace: u8,
    channel1_sweep_timer: u8,

    channel2_phase_counter: usize,
    channel2_length_timer: u8,
    channel2_volume: i8,
    channel2_envelope_timer: u8,
    channel2_frequency: u16,

    channel3_length_timer: u16,
    channel3_volume: u8,
    channel3_period_timer: u16,
    channel3_wave_ram_idx: u8,
    channel3_sample: u8,

    channel4_length_timer: u8,
    channel4_volume: i8,
    channel4_envelope_timer: u8,
    channel4_lsfr: u16,
    channel4_lsfr_timer: u32,

    hpf_left_capacitor: f32,
    hpf_right_capacitor: f32,

    // Registers
    nr52: u8, // Audio master control
    nr51: u8, // Sound panning
    nr50: u8, // Master volume & VIN panning

    nr10: u8, // Channel 1 sweep
    nr11: u8, // Channel 1 length timer & duty cycle
    nr12: u8, // Channel 1 volume & envelope
    nr13: u8, // Channel 1 period low
    nr14: u8, // Channel 1 period high & control

    nr21: u8, // Channel 2 length timer & duty cycle
    nr22: u8, // Channel 2 volume & envelope
    nr23: u8, // Channel 2 period low
    nr24: u8, // Channel 2 period high & control

    nr30: u8, // Channel 3 DAC enable
    nr31: u8, // Channel 3 length timer
    nr32: u8, // Channel 3 output level
    nr33: u8, // Channel 3 period low
    nr34: u8, // Channel 3 period high & control
    wave_pattern_ram: [u8; 16],

    nr41: u8, // Channel 4 length timer
    nr42: u8, // Channel 4 volume & envelope
    nr43: u8, // Channel 4 frequency & randomness
    nr44: u8, // Channel 4 control
}

impl Apu {
    pub fn new() -> Apu {
        Apu {
            audio_output: None,
            counter: 0,
            channel1_phase_counter: 0,
            channel1_length_timer: 63,
            channel1_volume: 3,
            channel1_envelope_timer: 7,
            channel1_frequency: 2047,
            channel1_sweep_frequency: 2047,
            channel1_sweep_pace: 0,
            channel1_sweep_timer: 8,
            channel2_phase_counter: 0,
            channel2_length_timer: 63,
            channel2_volume: 0,
            channel2_envelope_timer: 8,
            channel2_frequency: 2047,
            channel3_length_timer: 255,
            channel3_volume: 0,
            channel3_period_timer: 2,
            channel3_wave_ram_idx: 1,
            channel3_sample: 0,
            channel4_length_timer: 63,
            channel4_volume: 0,
            channel4_envelope_timer: 8,
            channel4_lsfr: 0,
            channel4_lsfr_timer: 1,
            hpf_left_capacitor: 0.0,
            hpf_right_capacitor: 0.0,
            nr52: 0xF1,
            nr51: 0xF3,
            nr50: 0x77,
            nr10: 0x80,
            nr11: 0xBF,
            nr12: 0x3F,
            nr13: 0xFF,
            nr14: 0xBF,
            nr21: 0x3F,
            nr22: 0x00,
            nr23: 0xFF,
            nr24: 0xBF,
            nr30: 0x7F,
            nr31: 0xFF,
            nr32: 0x9F,
            nr33: 0xFF,
            nr34: 0xBF,
            wave_pattern_ram: [0; 16],
            nr41: 0xFF,
            nr42: 0x00,
            nr43: 0x00,
            nr44: 0xBF,
        }
    }

    pub fn tick(&mut self) {
        self.counter = self.counter.wrapping_add(1);
        self.channel1_update();
        self.channel2_update();
        self.channel3_update();
        self.channel4_update();

        // Apu frequency is 32,768 Hz, so a sample is produced every 4,194,304 / 32,768 = 128 tick
        if self.counter.is_multiple_of(128) {
            // Sample and push to the audio output queue.
            let sample = self.sample();
            if let Some(audio_output) = self.audio_output.as_mut() {
                audio_output.push(sample.0, sample.1)
            }
        }
    }

    fn channel1_trigger(&mut self) {
        // Enable channel
        self.nr52 |= 1;

        // Reset length timer if expired
        if self.channel1_length_timer == 64 {
            self.channel1_length_timer = self.nr11 & 0b11_1111;
        }

        // Set the period divider
        self.channel1_frequency = (((self.nr14 & 0b111) as u16) << 8) + self.nr13 as u16;
        self.channel1_sweep_frequency = self.channel1_frequency;

        // Reset envelope timer
        self.channel1_envelope_timer = {
            let envelope_period = self.nr12 & 0b111;
            if envelope_period == 0 {
                8
            } else {
                envelope_period
            }
        };

        // Reset volume
        let initial_volume = (self.nr12 & 0b1111_0000) >> 4;
        self.channel1_volume = initial_volume as i8;

        // Sweep pace
        self.channel1_sweep_pace = (self.nr10 & 0b111_0000) >> 4;
        self.set_sweep_timer();
        // If pace is non-zero the overflow check is performed
        if self.channel1_sweep_pace != 0 && self.calculate_sweep_frequency() > 2047 {
            self.nr52 &= 0xFE;
        }
    }

    fn channel1_update(&mut self) {
        // The length timer clocks at 256Hz: one count every 16,384 CPU ticks.
        if self.counter.is_multiple_of(16_384) && self.length_is_enabled(Channel::Channel1) {
            self.channel1_length_timer = (self.channel1_length_timer + 1).clamp(0, 64);
            if self.channel1_length_timer == 64 {
                self.nr52 &= !0b1;
            }
        }

        if !self.channel_is_on(Channel::Channel1) {
            return;
        }

        // The envelope timer clocks at 64Hz: one count every 65,536 CPU ticks.
        if self.counter.is_multiple_of(65_536) {
            self.channel1_envelope_timer -= 1;

            if self.channel1_envelope_timer == 0 {
                // Reset timer
                self.channel1_envelope_timer = {
                    let envelope_period = self.nr12 & 0b111;
                    if envelope_period == 0 {
                        8
                    } else {
                        envelope_period
                    }
                };

                // Update envelope value
                let direction = (self.nr12 >> 3) & 1;
                self.channel1_volume = match direction {
                    0 => self.channel1_volume - 1,
                    1 => self.channel1_volume + 1,
                    _ => unreachable!("1 bit value"),
                }
                .clamp(0, 15);
            }
        }

        // The sweep timer clocks at 128Hz: one count every 32,768 CPU ticks.
        if self.counter.is_multiple_of(32_768) {
            self.channel1_sweep_timer -= 1;

            if self.channel1_sweep_timer == 0 {
                // Reset timer
                self.set_sweep_timer();

                // Get new frequency, if it overflows the channel is disabled
                // even if the pace is 0!!!
                let new_frequency = self.calculate_sweep_frequency();
                if new_frequency > 2047 {
                    self.nr52 &= 0xFE;
                } else if self.channel1_sweep_pace != 0 {
                    // Write back to hw registers
                    let bytes = (new_frequency as u16).to_le_bytes();
                    self.nr13 = bytes[0];
                    self.nr14 = {
                        let new = bytes[1] & 0b111;
                        let old = self.nr14 & 0b1111_1000;
                        new | old
                    };

                    // Overwrite frequency
                    self.channel1_frequency = new_frequency as u16;
                    self.channel1_sweep_frequency = new_frequency as u16;

                    // Overflow check is run again but without writes
                    if self.calculate_sweep_frequency() > 2047 {
                        self.nr52 &= 0xFE;
                    }
                }
            }
        }

        // Waveform counter
        self.channel1_phase_counter = self.channel1_phase_counter.wrapping_add(1);
    }

    fn channel1_sample(&self) -> u8 {
        let wave_duty = (self.nr11 & 0b1100_0000) >> 6;
        let waveform = get_waveform(wave_duty);

        let period = (2048 - self.channel1_frequency) * 4;
        let phase = (self.channel1_phase_counter / (period as usize)) % 8;

        waveform[phase] * (self.channel1_volume as u8)
    }

    fn set_sweep_timer(&mut self) {
        self.channel1_sweep_timer = match self.channel1_sweep_pace {
            0 => 8,
            _ => self.channel1_sweep_pace,
        };
    }

    /// Calculate the shifted frequency from the sweep.
    /// The return value should be checked for overflow.
    fn calculate_sweep_frequency(&self) -> usize {
        let sweep_direction = (self.nr10 & (1 << 3)) >> 3;
        let sweep_step = self.nr10 & 0b111;
        let delta = (self.channel1_sweep_frequency as usize) >> sweep_step;
        match sweep_direction {
            0 => self.channel1_sweep_frequency as usize + delta,
            1 => self.channel1_sweep_frequency as usize - delta,
            _ => unreachable!("1 bit value"),
        }
    }

    fn channel2_trigger(&mut self) {
        // Enable channel
        self.nr52 |= 0b10;

        // Reset length timer if expired
        if self.channel2_length_timer == 64 {
            self.channel2_length_timer = self.nr21 & 0b11_1111;
        }

        // Set the period divider
        self.channel2_frequency = (((self.nr24 & 0b111) as u16) << 8) + self.nr23 as u16;

        // Reset envelope timer
        self.channel2_envelope_timer = {
            let envelope_period = self.nr22 & 0b111;
            if envelope_period == 0 {
                8
            } else {
                envelope_period
            }
        };

        // Reset volume
        let initial_volume = (self.nr22 & 0b1111_0000) >> 4;
        self.channel2_volume = initial_volume as i8;
    }

    fn channel2_update(&mut self) {
        // The length timer clocks at 256Hz: one count every 16,384 CPU ticks.
        if self.counter.is_multiple_of(16_384) && self.length_is_enabled(Channel::Channel2) {
            self.channel2_length_timer = (self.channel2_length_timer + 1).clamp(0, 64);
            if self.channel2_length_timer == 64 {
                self.nr52 &= !0b10;
            }
        }

        if !self.channel_is_on(Channel::Channel2) {
            return;
        }

        // The envelope timer clocks at 64Hz: one count every 65,536 CPU ticks.
        if self.counter.is_multiple_of(65_536) {
            self.channel2_envelope_timer -= 1;

            if self.channel2_envelope_timer == 0 {
                // Reset timer
                self.channel2_envelope_timer = {
                    let envelope_period = self.nr22 & 0b111;
                    if envelope_period == 0 {
                        8
                    } else {
                        envelope_period
                    }
                };

                // Update envelope value
                let direction = (self.nr22 >> 3) & 1;
                self.channel2_volume = match direction {
                    0 => self.channel2_volume - 1,
                    1 => self.channel2_volume + 1,
                    _ => unreachable!("1 bit value"),
                }
                .clamp(0, 15);
            }
        }

        // Waveform counter
        self.channel2_phase_counter = self.channel2_phase_counter.wrapping_add(1);
    }

    fn channel2_sample(&self) -> u8 {
        let wave_duty = (self.nr21 & 0b1100_0000) >> 6;
        let waveform = get_waveform(wave_duty);

        let period = (2048 - self.channel2_frequency) * 4;
        let phase = (self.channel2_phase_counter / (period as usize)) % 8;

        waveform[phase] * (self.channel2_volume as u8)
    }

    fn channel3_update(&mut self) {
        // The length timer clocks at 256Hz: one count every 16,384 CPU ticks.
        if self.counter.is_multiple_of(16_384) && self.length_is_enabled(Channel::Channel3) {
            self.channel3_length_timer = (self.channel3_length_timer + 1).clamp(0, 256);
            if self.channel3_length_timer == 256 {
                self.nr52 &= !0b100;
            }
        }

        if !self.channel_is_on(Channel::Channel3) {
            return;
        }

        // Update wave ram sample
        self.channel3_period_timer -= 1;
        if self.channel3_period_timer == 0 {
            // Update wave ram sample
            self.channel3_wave_ram_idx = (self.channel3_wave_ram_idx + 1) & 0x1F;
            self.channel3_sample = {
                let byte_idx = (self.channel3_wave_ram_idx / 2) as usize;
                let byte = self.wave_pattern_ram[byte_idx];
                // Sample is a nibble
                match self.channel3_wave_ram_idx & 1 {
                    0 => byte >> 4,
                    1 => byte & 0x0F,
                    _ => unreachable!("One bit value"),
                }
            };

            // Reset timer
            self.set_channel3_period_timer();
        }
    }

    fn channel3_trigger(&mut self) {
        // Enable channel
        self.nr52 |= 0b100;

        // Reset length timer if expired
        if self.channel3_length_timer == 256 {
            self.channel3_length_timer = self.nr31 as u16;
        }

        // Set the period divider
        self.set_channel3_period_timer();

        // Reset volume
        self.channel3_volume = self.nr32 & 0b110_0000;

        // Reset wave ram index
        self.channel3_wave_ram_idx = 0;
    }

    /// Channel 3 returns the stored wave ram sample, with volume applied
    fn channel3_sample(&self) -> u8 {
        match (self.nr32 >> 5) & 0b11 {
            0b00 => 0,                         // mute
            0b01 => self.channel3_sample,      // full
            0b10 => self.channel3_sample >> 1, // 50%
            0b11 => self.channel3_sample >> 2, // 25%
            _ => unreachable!("2 bit value"),
        }
    }

    fn set_channel3_period_timer(&mut self) {
        let frequency = (((self.nr34 & 0b111) as u16) << 8) + self.nr33 as u16;
        self.channel3_period_timer = (2048 - frequency) * 2;
    }

    fn channel4_update(&mut self) {
        // The length timer clocks at 256Hz: one count every 16,384 CPU ticks.
        if self.counter.is_multiple_of(16_384) && self.length_is_enabled(Channel::Channel4) {
            self.channel4_length_timer = (self.channel4_length_timer + 1).clamp(0, 64);
            if self.channel4_length_timer == 64 {
                self.nr52 &= !0b1000;
            }
        }

        if !self.channel_is_on(Channel::Channel4) {
            return;
        }

        // The envelope timer clocks at 64Hz: one count every 65,536 CPU ticks.
        if self.counter.is_multiple_of(65_536) {
            self.channel4_envelope_timer -= 1;

            if self.channel4_envelope_timer == 0 {
                // Reset timer
                self.channel4_envelope_timer = {
                    let envelope_period = self.nr42 & 0b111;
                    if envelope_period == 0 {
                        8
                    } else {
                        envelope_period
                    }
                };

                // Update envelope value
                let direction = (self.nr42 >> 3) & 1;
                self.channel4_volume = match direction {
                    0 => self.channel4_volume - 1,
                    1 => self.channel4_volume + 1,
                    _ => unreachable!("1 bit value"),
                }
                .clamp(0, 15);
            }
        }

        // Shift being 14 or 15 prevents the channel from being clocked
        let shift = self.nr43 >> 4;
        if shift < 14 {
            self.channel4_lsfr_timer -= 1;
        }

        if self.channel4_lsfr_timer == 0 {
            let divisor = (self.nr43 & 0b111) as u32;
            // `divisor * 16` because LSFR clocks at 262,144Hz against CPU's 4,194,304Hz
            // `divisor == 0` is treated as 0.5
            self.channel4_lsfr_timer = (1 << shift) * if divisor == 0 { 8 } else { divisor * 16 };

            // Shift
            let result = {
                let lsfr_bit0 = self.channel4_lsfr & 1;
                let lsfr_bit1 = (self.channel4_lsfr >> 1) & 1;
                (lsfr_bit0 ^ lsfr_bit1) ^ 1
            };
            self.channel4_lsfr = (self.channel4_lsfr & 0x7FFF) + (result << 15);

            // In short mode, result is copied to bit 7 as well
            if ((self.nr43 >> 3) & 1) == 1 {
                self.channel4_lsfr = (self.channel4_lsfr & 0xFF7F) + (result << 7);
            }

            self.channel4_lsfr >>= 1;
        };
    }

    fn channel4_trigger(&mut self) {
        // Enable channel
        self.nr52 |= 0b1000;

        // Reset length timer if expired
        if self.channel4_length_timer == 64 {
            self.channel4_length_timer = self.nr41 & 0b11_1111;
        }

        // Reset envelope timer
        self.channel4_envelope_timer = {
            let envelope_period = self.nr42 & 0b111;
            if envelope_period == 0 {
                8
            } else {
                envelope_period
            }
        };

        // Reset volume
        let initial_volume = (self.nr42 & 0b1111_0000) >> 4;
        self.channel4_volume = initial_volume as i8;

        // Reset LFSR bits
        self.channel4_lsfr = 0;
    }

    fn channel4_sample(&self) -> u8 {
        match self.channel4_lsfr & 1 {
            0 => 0,
            1 => self.channel4_volume as u8,
            _ => unreachable!("1-bit value"),
        }
    }

    fn sample(&mut self) -> (f32, f32) {
        // Get channels out
        let channel1_out = if self.channel_is_on(Channel::Channel1) {
            self.channel1_sample()
        } else {
            0
        };
        let channel2_out = if self.channel_is_on(Channel::Channel2) {
            self.channel2_sample()
        } else {
            0
        };
        let channel3_out = if self.channel_is_on(Channel::Channel3) {
            self.channel3_sample()
        } else {
            0
        };
        let channel4_out = if self.channel_is_on(Channel::Channel4) {
            self.channel4_sample()
        } else {
            0
        };

        // If DAC is disabled, no sound
        let dacs_enabled = self.dac_is_on(Channel::Channel1)
            || self.dac_is_on(Channel::Channel2)
            || self.dac_is_on(Channel::Channel3)
            || self.dac_is_on(Channel::Channel4);
        if !dacs_enabled {
            return (0.0, 0.0);
        }

        // Apply DAC
        let dac1 = if self.dac_is_on(Channel::Channel1) {
            dac(channel1_out)
        } else {
            0.0
        };
        let dac2 = if self.dac_is_on(Channel::Channel2) {
            dac(channel2_out)
        } else {
            0.0
        };
        let dac3 = if self.dac_is_on(Channel::Channel3) {
            dac(channel3_out)
        } else {
            0.0
        };
        let dac4 = if self.dac_is_on(Channel::Channel4) {
            dac(channel4_out)
        } else {
            0.0
        };

        // Mixer
        let mixed = {
            let mut left = 0.0;
            let mut right = 0.0;

            if self.nr51 & (1 << 7) != 0 {
                left += dac4;
            }
            if self.nr51 & (1 << 6) != 0 {
                left += dac3;
            }
            if self.nr51 & (1 << 5) != 0 {
                left += dac2;
            }
            if self.nr51 & (1 << 4) != 0 {
                left += dac1;
            }
            if self.nr51 & (1 << 3) != 0 {
                right += dac4;
            }
            if self.nr51 & (1 << 2) != 0 {
                right += dac3;
            }
            if self.nr51 & (1 << 1) != 0 {
                right += dac2;
            }
            if self.nr51 & 1 != 0 {
                right += dac1;
            }
            (left / 4.0, right / 4.0)
        };

        // Volume
        let sample = {
            let left_scale = ((self.nr50 & 0b0111_0000) >> 4) as f32 / 8.0;
            let right_scale = (self.nr50 & 0b111) as f32 / 8.0;
            (mixed.0 * left_scale, mixed.1 * right_scale)
        };

        // HPF
        let left = sample.0 - self.hpf_left_capacitor;
        let right = sample.1 - self.hpf_right_capacitor;

        self.hpf_left_capacitor = sample.0 - left * CAPACITOR_CHANGE_RATE;
        self.hpf_right_capacitor = sample.1 - right * CAPACITOR_CHANGE_RATE;

        (left, right)
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            0xFF10 => self.nr10,
            0xFF11 => self.nr11 | 0b0011_1111,
            0xFF12 => self.nr12,
            0xFF13 => OPEN_BUS_DATA,
            0xFF14 => self.nr14 | 0b1011_1111,

            0xFF15 => OPEN_BUS_DATA, // unused register

            0xFF16 => self.nr21 | 0b0011_1111,
            0xFF17 => self.nr22,
            0xFF18 => OPEN_BUS_DATA,
            0xFF19 => self.nr24 | 0b1011_1111,

            0xFF1A => self.nr30,
            0xFF1B => OPEN_BUS_DATA,
            0xFF1C => self.nr32,
            0xFF1D => OPEN_BUS_DATA,
            0xFF1E => self.nr34 | 0b1011_1111,

            0xFF20 => OPEN_BUS_DATA,
            0xFF21 => self.nr42,
            0xFF22 => self.nr43,
            0xFF23 => self.nr44 | 0b1011_1111,

            0xFF24 => self.nr50,
            0xFF25 => self.nr51,
            0xFF26 => self.nr52,

            0xFF30..=0xFF3F => self.wave_pattern_ram[(address - 0xFF30) as usize],
            _ => unreachable!("Not audio registers"),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        // While APU is off only NR52 and wave ram can be written to
        if !self.is_on() && address != 0xFF26 && !(0xFF30..=0xFF3F).contains(&address) {
            return;
        }

        match address {
            0xFF10 => self.nr10 = value,
            0xFF11 => {
                self.nr11 = value;
                // Reset length timer
                self.channel1_length_timer = self.nr11 & 0b11_1111;
            }
            0xFF12 => {
                let dac_was_on = self.dac_is_on(Channel::Channel1);
                self.nr12 = value;

                // Turning DAC off disables channel
                if dac_was_on && !self.dac_is_on(Channel::Channel1) {
                    self.nr52 &= 0b1111_1110;
                }
            }
            0xFF13 => self.nr13 = value,
            0xFF14 => {
                self.nr14 = value;
                // setting bit 7 triggers the channel
                if value >> 7 == 1 {
                    self.channel1_trigger();
                }
            }

            0xFF15 => {} // Unused register

            0xFF16 => {
                self.nr21 = value;
                // Reset length timer
                self.channel2_length_timer = self.nr21 & 0b11_1111;
            }
            0xFF17 => {
                let dac_was_on = self.dac_is_on(Channel::Channel2);
                self.nr22 = value;

                // Turning DAC off disables channel
                if dac_was_on && !self.dac_is_on(Channel::Channel2) {
                    self.nr52 &= 0b1111_1101;
                }
            }
            0xFF18 => self.nr23 = value,
            0xFF19 => {
                self.nr24 = value;
                // setting bit 7 triggers the channel
                if value >> 7 == 1 {
                    self.channel2_trigger();
                }
            }

            0xFF1A => {
                let dac_was_on = self.dac_is_on(Channel::Channel3);
                self.nr30 = value;

                // Turning DAC off disables channel
                if dac_was_on && !self.dac_is_on(Channel::Channel3) {
                    self.nr52 &= 0b1111_1011;
                }
            }
            0xFF1B => {
                self.nr31 = value;
                // Reset length timer
                self.channel3_length_timer = self.nr31 as u16;
            }
            0xFF1C => self.nr32 = value,
            0xFF1D => self.nr33 = value,
            0xFF1E => {
                self.nr34 = value;
                // setting bit 7 triggers the channel
                if value >> 7 == 1 {
                    self.channel3_trigger();
                }
            }

            0xFF20 => {
                self.nr41 = value;
                // Reset length timer
                self.channel4_length_timer = self.nr41 & 0b11_1111;
            }
            0xFF21 => {
                let dac_was_on = self.dac_is_on(Channel::Channel4);
                self.nr42 = value;

                // Turning DAC off disables channel
                if dac_was_on && !self.dac_is_on(Channel::Channel4) {
                    self.nr52 &= 0b1111_0111;
                }
            }
            0xFF22 => self.nr43 = value,
            0xFF23 => {
                self.nr44 = value;
                // setting bit 7 triggers the channel
                if value >> 7 == 1 {
                    self.channel4_trigger();
                }
            }

            0xFF24 => self.nr50 = value,
            0xFF25 => self.nr51 = value,
            0xFF26 => {
                let was_on = self.is_on();
                self.nr52 = (self.nr52 & 0b0111_1111) | (value & 0b1000_0000);

                // Turning off the APU clears registers
                if was_on && !self.is_on() {
                    self.clear_registers();
                }
            }

            0xFF30..=0xFF3F => self.wave_pattern_ram[(address - 0xFF30) as usize] = value,

            _ => unreachable!("Not audio registers"),
        };
    }

    /// Returns true if APU is on (bit 7 of NR52)
    fn is_on(&self) -> bool {
        self.nr52 & (1 << 7) != 0
    }

    /// Returns true if the channel is on (bit 'channel'-1 of NR52)
    fn channel_is_on(&self, channel: Channel) -> bool {
        match channel {
            Channel::Channel1 => self.nr52 & 1 != 0,
            Channel::Channel2 => self.nr52 & (1 << 1) != 0,
            Channel::Channel3 => self.nr52 & (1 << 2) != 0,
            Channel::Channel4 => self.nr52 & (1 << 3) != 0,
        }
    }

    /// Returns true if DAC is on for channel
    fn dac_is_on(&self, channel: Channel) -> bool {
        match channel {
            Channel::Channel1 => (self.nr12 & 0b1111_1000) != 0,
            Channel::Channel2 => (self.nr22 & 0b1111_1000) != 0,
            Channel::Channel3 => (self.nr30 & 0b1000_0000) != 0,
            Channel::Channel4 => (self.nr42 & 0b1111_1000) != 0,
        }
    }

    fn length_is_enabled(&self, channel: Channel) -> bool {
        match channel {
            Channel::Channel1 => (self.nr14 & (1 << 6)) != 0,
            Channel::Channel2 => (self.nr24 & (1 << 6)) != 0,
            Channel::Channel3 => (self.nr34 & (1 << 6)) != 0,
            Channel::Channel4 => (self.nr44 & (1 << 6)) != 0,
        }
    }

    /// Clear all registers except NR52 and wave RAM
    fn clear_registers(&mut self) {
        let reset_value = 0;
        self.nr52 &= 0b1111_0000;
        self.nr10 = reset_value;
        self.nr11 = reset_value;
        self.nr12 = reset_value;
        self.nr13 = reset_value;
        self.nr14 = reset_value;
        self.nr21 = reset_value;
        self.nr22 = reset_value;
        self.nr23 = reset_value;
        self.nr24 = reset_value;
        self.nr30 = reset_value;
        self.nr31 = reset_value;
        self.nr32 = reset_value;
        self.nr33 = reset_value;
        self.nr34 = reset_value;
        self.nr41 = reset_value;
        self.nr42 = reset_value;
        self.nr43 = reset_value;
        self.nr44 = reset_value;
        self.nr50 = reset_value;
        self.nr51 = reset_value;
    }
}

/// Digital to Analog Convert: 0x0 -> 1, 0xF -> -1.
fn dac(digital: u8) -> f32 {
    let slope = -1.0 / 7.5;
    ((digital as f32) * slope) + 1.0
}

fn get_waveform(index: u8) -> [u8; 8] {
    match index {
        0b00 => [1, 1, 1, 1, 1, 1, 1, 0],
        0b01 => [0, 1, 1, 1, 1, 1, 1, 0],
        0b10 => [0, 1, 1, 1, 1, 0, 0, 0],
        0b11 => [1, 0, 0, 0, 0, 0, 0, 1],
        _ => unreachable!("Waveform is indexed by an u2"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_output_volume_round_trips_float_bits() {
        let output = AudioOutput::new();
        assert_eq!(output.volume(), 1.0);

        output.set_volume(0.5);
        assert_eq!(output.volume(), 0.5);

        output.set_volume(0.0);
        assert_eq!(output.volume(), 0.0);

        output.set_volume(1.0);
        assert_eq!(output.volume(), 1.0);
    }

    #[test]
    fn high_pass_filter_decays_during_zero_input_when_dac_is_enabled() {
        let mut apu = Apu::new();
        apu.nr51 = 0;
        apu.hpf_left_capacitor = 0.5;

        let sample = apu.sample();

        assert_eq!(sample.0, -0.5);
        assert_eq!(apu.hpf_left_capacitor, 0.5 * CAPACITOR_CHANGE_RATE);
    }

    #[test]
    fn envelope_timer_clocks_every_65536_cpu_ticks() {
        let mut apu = Apu::new();
        apu.nr12 = 0x19;
        apu.channel1_volume = 4;
        apu.channel1_envelope_timer = 1;

        apu.counter = 65_535;
        apu.channel1_update();
        assert_eq!(apu.channel1_volume, 4);

        apu.counter = 65_536;
        apu.channel1_update();
        assert_eq!(apu.channel1_volume, 5);
    }

    #[test]
    fn sweep_timer_clocks_every_32768_cpu_ticks() {
        let mut apu = Apu::new();
        apu.nr10 = 0x11;
        apu.channel1_frequency = 800;
        apu.channel1_sweep_frequency = 800;
        apu.channel1_sweep_pace = 1;
        apu.channel1_sweep_timer = 1;

        apu.counter = 32_767;
        apu.channel1_update();
        assert_eq!(apu.channel1_frequency, 800);

        apu.counter = 32_768;
        apu.channel1_update();
        assert_eq!(apu.channel1_frequency, 1_200);
        assert_eq!(apu.nr13, 0xB0);
        assert_eq!(apu.nr14 & 0b111, 0b100);
    }

    #[test]
    fn envelope_direction_bit_controls_increase_and_decrease() {
        let mut apu = Apu::new();
        apu.nr52 |= 1 << 1;
        apu.nr12 = 0x19;
        apu.nr22 = 0x11;
        apu.channel1_volume = 5;
        apu.channel2_volume = 5;
        apu.channel1_envelope_timer = 1;
        apu.channel2_envelope_timer = 1;
        apu.counter = 65_536;

        apu.channel1_update();
        apu.channel2_update();

        assert_eq!(apu.channel1_volume, 6);
        assert_eq!(apu.channel2_volume, 4);
    }

    #[test]
    fn while_apu_is_off_only_nr52_and_wave_ram_can_be_written() {
        let mut apu = Apu::new();
        apu.nr52 = 0x70; // Set APU off
        apu.nr12 = 0x42;
        apu.wave_pattern_ram[0] = 0x12;

        apu.write(0xFF12, 0xFF); // Write to register
        apu.write(0xFF30, 0xAB); // Write wave RAM
        apu.write(0xFF26, 0x80); // Set APU on

        assert_eq!(apu.nr12, 0x42, "Channel register should remain unchanged");
        assert_eq!(apu.wave_pattern_ram[0], 0xAB, "Wave RAM should be updated");
        assert!(apu.is_on(), "APU should be on");
    }

    #[test]
    fn turning_apu_off_clears_registers() {
        let mut apu = Apu::new();
        apu.nr10 = 0x12;
        apu.nr21 = 0x34;
        apu.nr30 = 0x56;
        apu.nr41 = 0x78;
        apu.nr50 = 0x9A;
        apu.nr51 = 0xBC;
        apu.nr52 |= 0b0000_1111; // Set all channel status bits
        apu.wave_pattern_ram[3] = 0xDE;

        apu.write(0xFF26, 0); // Set APU off

        assert!(!apu.is_on(), "APU should be off");
        assert_eq!(apu.nr10, 0, "Channel 1 register should be cleared");
        assert_eq!(apu.nr21, 0, "Channel 2 register should be cleared");
        assert_eq!(apu.nr30, 0, "Channel 3 register should be cleared");
        assert_eq!(apu.nr41, 0, "Channel 4 register should be cleared");
        assert_eq!(apu.nr50, 0, "Master volume should be cleared");
        assert_eq!(apu.nr51, 0, "Panning should be cleared");
        assert_eq!(
            apu.nr52 & 0b0000_1111,
            0,
            "Channel status bits should be cleared"
        );
        assert_eq!(
            apu.wave_pattern_ram[3], 0xDE,
            "Wave RAM should remain unchanged"
        );
    }

    #[test]
    fn turning_any_dac_off_disables_its_channel() {
        let mut apu = Apu::new();
        apu.nr52 |= 0b0000_1111; // Set all channel status bits
        apu.nr12 = 0xF8;
        apu.nr22 = 0xF8;
        apu.nr30 = 0x80;
        apu.nr42 = 0xF8;

        apu.write(0xFF12, 0); // Write to NR12
        apu.write(0xFF17, 0); // Write to NR22
        apu.write(0xFF1A, 0); // Write to NR30
        apu.write(0xFF21, 0); // Write to NR42

        assert_eq!(
            apu.nr52 & 0b0000_1111,
            0,
            "All channel status bits should be cleared"
        );
    }

    #[test]
    fn test_serialization() {
        let mut apu = Apu::new();

        apu.nr30 = 0x12;
        apu.nr52 = 0xAA;
        apu.wave_pattern_ram[5] = 0x67;

        let serialized = rmp_serde::to_vec(&apu).unwrap();
        let deserialized: Apu = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(deserialized.nr30, apu.nr30);
        assert_eq!(deserialized.nr52, apu.nr52);
        assert_eq!(deserialized.wave_pattern_ram, apu.wave_pattern_ram);
    }

    #[test]
    fn test_dac() {
        assert_eq!(dac(0x0), 1.0);
        assert_eq!(dac(0xF), -1.0);
        assert_ne!(dac(0x1), dac(0x2));
    }
}
