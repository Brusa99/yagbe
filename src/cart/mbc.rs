// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::cell::RefCell;
use std::ops::{Index, IndexMut};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum MemoryBankController {
    NoMbc,
    Mbc1(Mbc1),
    Mbc2(Box<Mbc2>), // We box it to reduce enum size. Mbc2 has internal RAM
    Mbc3(Mbc3),
}

impl MemoryBankController {
    pub fn new(cart_mbc_type: u8, rom_size: usize) -> MemoryBankController {
        match cart_mbc_type {
            0x00 => MemoryBankController::NoMbc,
            0x01..=0x03 => MemoryBankController::Mbc1(Mbc1::new(rom_size)),
            0x05..=0x06 => MemoryBankController::Mbc2(Box::new(Mbc2::new())),
            0x0F..=0x13 => MemoryBankController::Mbc3(Mbc3::new()),
            0x19..=0x1E => todo!("Mbc5"),
            0x20 => todo!("Mbc6"),
            0x22 => todo!("Mbc7"),
            _ => unimplemented!(),
        }
    }

    /// True if 0xA000-0xBFFF is enabled
    pub fn ram_area_is_enabled(&self) -> bool {
        match self {
            MemoryBankController::NoMbc => true,
            MemoryBankController::Mbc1(mbc) => mbc.ram_enabled,
            MemoryBankController::Mbc2(mbc) => mbc.ram_enabled,
            MemoryBankController::Mbc3(mbc) => mbc.ram_or_rtc_enabled,
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match self {
            MemoryBankController::NoMbc => {}
            MemoryBankController::Mbc1(mbc) => mbc.write(address, value),
            MemoryBankController::Mbc2(mbc) => mbc.write(address, value),
            MemoryBankController::Mbc3(mbc) => mbc.write(address, value),
        }
    }

    pub fn get_rom_bank_0_idx(&self) -> usize {
        match self {
            MemoryBankController::NoMbc => 0,
            MemoryBankController::Mbc1(mbc) => mbc.get_rom_bank_0_idx(),
            MemoryBankController::Mbc2(_) => 0,
            MemoryBankController::Mbc3(_) => 0,
        }
    }

    pub fn get_rom_bank_n_idx(&self) -> usize {
        match self {
            MemoryBankController::NoMbc => 1,
            MemoryBankController::Mbc1(mbc) => mbc.get_rom_bank_n_idx(),
            MemoryBankController::Mbc2(mbc) => mbc.rom_bank_number as usize,
            MemoryBankController::Mbc3(mbc) => mbc.rom_bank_number as usize,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct RomBank(#[serde(with = "serde_bytes")] [u8; 16 * 1024]);

impl RomBank {
    pub fn new() -> RomBank {
        RomBank([0u8; 16 * 1024])
    }
}

impl AsRef<[u8]> for RomBank {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for RomBank {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Index<usize> for RomBank {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

#[derive(Serialize, Deserialize)]
pub struct RamBank(#[serde(with = "serde_bytes")] [u8; 8 * 1024]);

impl RamBank {
    pub fn new() -> RamBank {
        RamBank([0u8; 8 * 1024])
    }
}

impl AsRef<[u8]> for RamBank {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for RamBank {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Index<usize> for RamBank {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl IndexMut<usize> for RamBank {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

#[derive(Serialize, Deserialize)]
pub struct Mbc1 {
    // Registers
    rom_bank_number: u8,     // 7 bit register
    pub ram_bank_number: u8, // 2 bit register
    pub ram_enabled: bool,
    banking_mode: bool, // true => RAM, false => ROM

    // Other
    rom_bank_mask: u8,
}

impl Mbc1 {
    /// Create a new MBC1
    ///
    /// The rom size is given by 2 << cartridge[0x148]
    pub fn new(rom_size: usize) -> Mbc1 {
        // The rom size can only be a power of 2
        // by subtracting of we create the relative bit mask
        debug_assert!(rom_size.is_power_of_two());
        let rom_bank_mask = (rom_size as u8).wrapping_sub(1);

        Mbc1 {
            ram_enabled: false,
            rom_bank_number: 1,
            ram_bank_number: 0,
            banking_mode: false,
            rom_bank_mask,
        }
    }

    /// The MBC1 intercepts the following writes:
    ///
    /// - 0x0000 - 0x1FFF - writing 0xA to this region enables RAM, anything else disables it
    /// - 0x2000 - 0x3FFF - sets the ROM bank number, 5-bit, register. 0 is mapped to 1.
    /// - 0x4000 - 0x5FFF - sets the RAM bank number, 2-bit, register.
    /// - 0x6000 - 0x7FFF - sets the banking mode. 1 sets RAM mode, anything else ROM mode.
    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x1FFF => self.ram_enabled = value == 0xA,
            0x2000..=0x3FFF => {
                // ROM bank: 5 bits register
                let mut masked_value = value & 0x1F;

                // 0 is mapped to 1
                if masked_value == 0 {
                    masked_value = 1;
                }

                self.rom_bank_number = masked_value;
            }
            0x4000..=0x5FFF => {
                // RAM bank: 2 bits register
                self.ram_bank_number = value & 0x03
            }
            0x6000..=0x7FFF => self.banking_mode = (value & 0b1) == 0b1,
            _ => unreachable!(),
        }
    }

    /// Get the rom bank in 0x0000..=0x3FFF
    ///
    /// This is bank 0 except in advanced banking where the 2-bit ram register
    /// is used, so this can be 0x00, 0x20, 0x40, 0x60
    pub fn get_rom_bank_0_idx(&self) -> usize {
        let idx = match self.banking_mode {
            false => 0,
            true => self.ram_bank_number << 5,
        };
        (idx & self.rom_bank_mask) as usize
    }

    /// Get the rom bank in 0x4000..=0x7FFF
    ///
    /// This is given by the 7 bit register.
    /// In advanced banking mode the 2-bit ram register is also used to access
    /// up to 2MB of rom.
    pub fn get_rom_bank_n_idx(&self) -> usize {
        let idx = match self.banking_mode {
            false => self.rom_bank_number,
            true => self.rom_bank_number + (self.ram_bank_number << 5),
        };
        (idx & self.rom_bank_mask) as usize
    }
}

#[cfg(test)]
mod mbc1_tests {
    use super::Mbc1;

    #[test]
    fn test_ram_enabling() {
        let mut mbc = Mbc1::new(2 << 2);
        assert!(!mbc.ram_enabled);

        mbc.write(0x1000, 0xB);
        assert!(!mbc.ram_enabled);

        mbc.write(0x1A00, 0xA);
        assert!(mbc.ram_enabled);
    }

    #[test]
    fn test_rom_0_mapping() {
        let mut mbc = Mbc1::new(2 << 2);
        assert_eq!(mbc.get_rom_bank_0_idx(), 0);
        assert_eq!(mbc.get_rom_bank_n_idx(), 1);

        mbc.write(0x2100, 0);
        assert_eq!(mbc.get_rom_bank_n_idx(), 1);
    }

    #[test]
    fn test_rom_masking() {
        // Create mbc with 8 banks
        // only 2 bits are needed
        let mut mbc = Mbc1::new(2 << 2);
        assert_eq!(mbc.get_rom_bank_0_idx(), 0);
        assert_eq!(mbc.get_rom_bank_n_idx(), 1);

        mbc.write(0x2A00, 5);
        assert_eq!(mbc.get_rom_bank_n_idx(), 5);

        // 14 == 0b1110 should get masked to 0b110 == 6
        mbc.write(0x2A00, 14);
        assert_eq!(mbc.get_rom_bank_n_idx(), 6);
    }

    #[test]
    fn test_advanced_banking_mode() {
        // Create mbc with 128 banks
        // to access 'upper' banks, advanced mode + ram register are needed
        let mut mbc = Mbc1::new(2 << 6);
        assert_eq!(mbc.get_rom_bank_0_idx(), 0);
        assert_eq!(mbc.get_rom_bank_n_idx(), 1);

        // 82 == 0b10_10010
        // Basic banking mode => 0b10010 == 18
        mbc.write(0x3200, 82); // rom idx
        mbc.write(0x4400, 2); // ram idx
        assert_eq!(mbc.get_rom_bank_n_idx(), 18);
        assert_eq!(mbc.ram_bank_number, 2);

        // Enable advanced mode
        mbc.write(0x6800, 1);
        assert_eq!(mbc.get_rom_bank_n_idx(), 82);

        // Advanced mode also has the side effect that bank 0 is not always 0
        assert_eq!(mbc.get_rom_bank_0_idx(), 0x40);
    }

    #[test]
    fn test_serialization() {
        let mut mbc = Mbc1::new(2 << 2);
        mbc.write(0x1A00, 0xA);
        mbc.write(0x2100, 0);

        let serialized = rmp_serde::to_vec(&mbc).unwrap();
        let deserialized: Mbc1 = rmp_serde::from_slice(&serialized).unwrap();

        assert!(deserialized.ram_enabled);
        assert_eq!(deserialized.get_rom_bank_n_idx(), 1);
    }
}

#[derive(Serialize, Deserialize)]
pub struct Mbc2 {
    rom_bank_number: u8, // 4 bits since it can only have 16 banks
    pub ram_enabled: bool,

    #[serde(with = "serde_bytes")]
    internal_ram: [u8; 512],
}

impl Mbc2 {
    /// Create a new MBC2
    pub fn new() -> Mbc2 {
        Mbc2 {
            rom_bank_number: 1,
            ram_enabled: false,
            internal_ram: [0; 512],
        }
    }

    /// Writes to 0x0000–0x3FFF are intercepted for both the RAM enable and for the ROM bank number.
    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x3FFF => {
                let value = value & 0xF;
                // bit 8 of the address controls whether we are enabling ram or setting rom bank
                match address & (1 << 8) == 1 << 8 {
                    false => self.ram_enabled = value == 0xA,
                    true => {
                        self.rom_bank_number = value;
                        if value == 0 {
                            self.rom_bank_number = 1;
                        }
                    }
                }
            }
            0x4000..=0x7FFF => {} // voided
            _ => unreachable!(),
        }
    }

    /// Half bytes of internal ram are mirrored across 0xA000..=0xBFFF
    pub fn ram_read(&self, address: u16) -> u8 {
        debug_assert!(0xA000 <= address);
        debug_assert!(address <= 0xBFFF);

        let ram_index = ((address - 0xA000) % 512) as usize;
        let value = self.internal_ram[ram_index];

        // These are half bytes, so we mask them
        value & 0x0F
    }

    pub fn ram_write(&mut self, address: u16, value: u8) {
        debug_assert!(0xA000 <= address);
        debug_assert!(address <= 0xBFFF);

        let ram_index = ((address - 0xA000) % 512) as usize;
        self.internal_ram[ram_index] = value;
    }
}

#[cfg(test)]
mod mbc2_tests {
    use super::Mbc2;

    #[test]
    fn test_ram_enabling() {
        let mut mbc = Mbc2::new();
        assert!(!mbc.ram_enabled);

        mbc.write(0x00FF, 0xA);
        assert!(mbc.ram_enabled, "0xA enables ram");

        mbc.write(0x04FF, 0xB);
        assert!(!mbc.ram_enabled, "A value neq to 0xA disables ram");

        mbc.write(0x3F00, 0xA);
        assert!(
            !mbc.ram_enabled,
            "Address has bit 8 set, it doesn't affect ram"
        );
    }

    #[test]
    fn test_rom_bank_idx_setting() {
        let mut mbc = Mbc2::new();
        assert_eq!(mbc.rom_bank_number, 1);

        mbc.write(0x00FF, 0xA);
        assert_eq!(mbc.rom_bank_number, 1, "Address has bit 8 clear");

        mbc.write(0x3F00, 0xA);
        assert_eq!(mbc.rom_bank_number, 0xA);

        mbc.write(0x01FF, 0x0);
        assert_eq!(mbc.rom_bank_number, 1, "0 gets mapped to 1");
    }

    #[test]
    fn test_ram_mirroring() {
        let mut mbc = Mbc2::new();
        mbc.ram_write(0xA412, 0xF4);
        assert_eq!(mbc.ram_read(0xA012), 0x04);
    }

    #[test]
    fn test_serialization() {
        let mut mbc = Mbc2::new();
        mbc.write(0x00FF, 0xA);
        mbc.write(0x3F00, 0xA);

        let serialized = rmp_serde::to_vec(&mbc).unwrap();
        let deserialized: Mbc2 = rmp_serde::from_slice(&serialized).unwrap();

        assert!(deserialized.ram_enabled);
        assert_eq!(deserialized.rom_bank_number, 0xA);
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum MappedRamOrRtc {
    Ram(u8), // RAM bank
    RtcS,    // Seconds
    RtcM,    // Minutes
    RtcH,    // Hours
    RtcDl,   // Lower 8 bits of Day Counter
    RtcDh,   // Upper 1 bit of Day Counter, Carry Bit, Halt Flag
}

/// Tracks wall-time
#[derive(Serialize, Deserialize)]
pub struct RealTimeClock {
    // Registers
    live_seconds: u8,
    latched_seconds: u8,

    live_minutes: u8,
    latched_minutes: u8,

    live_hours: u8,
    latched_hours: u8,

    // On the hardware there are two registers DayLow and DayHigh.
    // DayHigh uses bit 0 as the 9nth bit of the day
    // and bits 6 and 7 as Halt and Carry respectively
    live_days: u16,
    latched_days: u16,

    halt: bool,
    day_carry: bool,

    // Other
    #[serde(skip, default = "Instant::now")]
    last_update: Instant,
}

impl RealTimeClock {
    pub fn new() -> RealTimeClock {
        RealTimeClock {
            live_seconds: 0,
            live_minutes: 0,
            live_hours: 0,
            live_days: 0,
            latched_seconds: 0,
            latched_minutes: 0,
            latched_hours: 0,
            latched_days: 0,
            halt: false,
            day_carry: false,
            last_update: Instant::now(),
        }
    }

    /// Copy values from live register to latched ones
    pub fn latch(&mut self) {
        self.update();

        self.latched_seconds = self.live_seconds;
        self.latched_minutes = self.live_minutes;
        self.latched_hours = self.live_hours;
        self.latched_days = self.live_days;
    }

    /// Increment the registers by elapsed time since last update
    pub fn update(&mut self) {
        let now = Instant::now();

        if !self.halt {
            let seconds_passed = now.duration_since(self.last_update).as_secs();

            if seconds_passed > 0 {
                // Add the seconds to last_update to preserve sub second remainders
                self.last_update += Duration::from_secs(seconds_passed);

                // Update registers
                let total_secs = self.live_seconds as u64 + seconds_passed;
                self.live_seconds = (total_secs % 60) as u8;
                let total_mins = self.live_minutes as u64 + (total_secs / 60);

                self.live_minutes = (total_mins % 60) as u8;
                let total_hrs = self.live_hours as u64 + (total_mins / 60);

                self.live_hours = (total_hrs % 24) as u8;
                let total_days = self.live_days as u64 + (total_hrs / 24);

                if total_days > 511 {
                    self.day_carry = true;
                }
                self.live_days = (total_days % 512) as u16; // 9-bit counter wraps at 512
            }
        } else {
            // Clock shouldn't be ticking while halted
            // by setting the last_update to now, when it un-halts
            // it will perceive only the last passed time
            self.last_update = Instant::now();
        }
    }

    pub fn read_register(&mut self, register: MappedRamOrRtc) -> u8 {
        self.update();
        match register {
            MappedRamOrRtc::Ram(_) => unreachable!(),
            MappedRamOrRtc::RtcS => self.latched_seconds,
            MappedRamOrRtc::RtcM => self.latched_minutes,
            MappedRamOrRtc::RtcH => self.latched_hours,
            MappedRamOrRtc::RtcDl => self.latched_days.to_le_bytes()[0],
            MappedRamOrRtc::RtcDh => {
                let day_bit_8 = ((self.latched_days >> 8) & 1) as u8;
                let halt_bit = (self.halt as u8) << 6;
                let carry_bit = (self.day_carry as u8) << 7;

                day_bit_8 | halt_bit | carry_bit
            }
        }
    }

    pub fn write_register(&mut self, register: MappedRamOrRtc, value: u8) {
        self.update();
        match register {
            MappedRamOrRtc::Ram(_) => unreachable!(),
            MappedRamOrRtc::RtcS => self.live_seconds = value,
            MappedRamOrRtc::RtcM => self.live_minutes = value,
            MappedRamOrRtc::RtcH => self.live_hours = value,
            MappedRamOrRtc::RtcDl => {
                let hi = self.live_days.to_le_bytes()[1];
                self.live_days = u16::from_le_bytes([value, hi]);
            }
            MappedRamOrRtc::RtcDh => {
                self.live_days = (self.live_days & 0x00FF) | (((value & 0x01) as u16) << 8);
                self.halt = (value & (1 << 6)) != 0;
                self.day_carry = (value & (1 << 7)) != 0;
            }
        };
    }
}

#[derive(Serialize, Deserialize)]
pub struct Mbc3 {
    rom_bank_number: u8, // 7 bit register
    pub mapped_ram_area: MappedRamOrRtc,
    ram_or_rtc_enabled: bool,
    pub rtc: RefCell<RealTimeClock>,
    last_latch_write: u8,
}

impl Mbc3 {
    /// Create a new MBC3
    pub fn new() -> Mbc3 {
        Mbc3 {
            rom_bank_number: 1,
            mapped_ram_area: MappedRamOrRtc::Ram(0),
            ram_or_rtc_enabled: false,
            rtc: RefCell::new(RealTimeClock::new()),
            last_latch_write: 0xFF, // anything different from 0x00
        }
    }

    /// Writes to cart ROM are interpreted as:
    /// - 0x0000..=0x1FFF: RAM and timer enable
    /// - 0x2000..=0x3FFF: ROM bank selection
    /// - 0x4000..=0x5FFF: RAM bank or RTC register selection
    /// - 0x6000..=0x7FFF: RTC Latching
    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x1FFF => self.ram_or_rtc_enabled = value == 0xA,
            0x2000..=0x3FFF => {
                self.rom_bank_number = match value {
                    0 => 1,
                    _ => value,
                }
            }
            0x4000..=0x5FFF => match value {
                0x00..=0x07 => self.mapped_ram_area = MappedRamOrRtc::Ram(value),
                0x08 => self.mapped_ram_area = MappedRamOrRtc::RtcS,
                0x09 => self.mapped_ram_area = MappedRamOrRtc::RtcM,
                0x0A => self.mapped_ram_area = MappedRamOrRtc::RtcH,
                0x0B => self.mapped_ram_area = MappedRamOrRtc::RtcDl,
                0x0C => self.mapped_ram_area = MappedRamOrRtc::RtcDh,
                _ => panic!("Invalid write value"),
            },
            0x6000..=0x7FFF => {
                if self.last_latch_write == 0x00 && value == 0x01 {
                    self.rtc.borrow_mut().latch();
                }
                self.last_latch_write = value;
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod mbc3_tests {
    use super::MappedRamOrRtc;
    use super::Mbc3;
    use std::assert_matches;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_ram_enabling() {
        let mut mbc = Mbc3::new();
        assert!(!mbc.ram_or_rtc_enabled);

        mbc.write(0x1000, 0xB);
        assert!(!mbc.ram_or_rtc_enabled);

        mbc.write(0x1A00, 0xA);
        assert!(mbc.ram_or_rtc_enabled);
    }

    #[test]
    fn test_rom_selection() {
        let mut mbc = Mbc3::new();
        assert_eq!(mbc.rom_bank_number, 1);

        mbc.write(0x2100, 3);
        assert_eq!(mbc.rom_bank_number, 3);

        mbc.write(0x3130, 0);
        assert_eq!(mbc.rom_bank_number, 1);
    }

    #[test]
    fn test_mapped_ram_area() {
        let mut mbc = Mbc3::new();
        assert_matches!(mbc.mapped_ram_area, MappedRamOrRtc::Ram(0));

        mbc.write(0x4100, 3);
        assert_matches!(mbc.mapped_ram_area, MappedRamOrRtc::Ram(3));

        mbc.write(0x5099, 9);
        assert_matches!(mbc.mapped_ram_area, MappedRamOrRtc::RtcM);

        mbc.write(0x5109, 0xC);
        assert_matches!(mbc.mapped_ram_area, MappedRamOrRtc::RtcDh);
    }

    #[test]
    fn test_clock_latching() {
        let mut mbc = Mbc3::new();

        // Wait in the same latch
        let s1 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        sleep(Duration::from_millis(1100));
        let s2 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        assert_eq!(s1, s2);

        // 0x0 followed by anything other than 0x1 doesn't change the latching
        let s1 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        mbc.write(0x7001, 0x0);
        mbc.write(0x7002, 0xA);
        mbc.write(0x7003, 0x1);
        sleep(Duration::from_millis(1100));
        let s2 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        assert_eq!(s1, s2);

        // Wait in the same latch
        let s1 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);
        sleep(Duration::from_millis(1100));
        let s2 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        assert_ne!(s1, s2);
    }

    #[test]
    fn test_clock_write_smh() {
        let mut mbc = Mbc3::new();

        mbc.rtc.borrow_mut().write_register(MappedRamOrRtc::RtcS, 6);
        mbc.rtc.borrow_mut().write_register(MappedRamOrRtc::RtcM, 2);
        mbc.rtc.borrow_mut().write_register(MappedRamOrRtc::RtcH, 4);

        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);

        let s = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);
        let m = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcM);
        let h = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcH);

        assert!(s >= 6);
        assert_eq!(m, 2);
        assert_eq!(h, 4);
    }

    #[test]
    fn test_clock_write_days() {
        let mut mbc = Mbc3::new();

        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcS, 58);
        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcM, 59);
        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcH, 23);
        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcDl, 255);

        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);

        let dl = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDl);
        let dh = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDh);

        assert_eq!(dl, 255);
        assert_eq!(dh, 0b0000_0000);

        // Waiting for 2 seconds should trigger the counter
        sleep(Duration::from_secs(2));

        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);

        let dl = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDl);
        let dh = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDh);

        assert_eq!(dl, 0);
        assert_eq!(dh, 0b0000_0001);
    }

    #[test]
    fn test_clock_halt() {
        let mut mbc = Mbc3::new();

        // Halt the clock
        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcDh, 0b0100_0000);
        let dh = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDh);
        assert_eq!(dh, 0b0100_0000);

        // Measure seconds at T0
        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);
        let s1 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);

        sleep(Duration::from_millis(1100));

        // Remeasure after sleep
        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);
        let s2 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);

        // Since the clock is halted, it shouldn't change
        assert_eq!(s1, s2);

        // Resume the clock
        mbc.rtc
            .borrow_mut()
            .write_register(MappedRamOrRtc::RtcDh, 0);
        let dh = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcDh);
        assert_eq!(dh, 0b0000_0000);

        sleep(Duration::from_millis(1100));

        // Remeasure after sleep
        mbc.write(0x6601, 0x0);
        mbc.write(0x6602, 0x1);
        let s3 = mbc.rtc.borrow_mut().read_register(MappedRamOrRtc::RtcS);

        assert_ne!(s3, s2);
    }
}
