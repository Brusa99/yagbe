// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

//! Cartridge
//!
//! Data is mapped to the bus as follows:
//!
//! 0x0000 - 0x3FFF - ROM Bank 0
//!     0x0000 - 0x00FF - Logo
//!     0x0100 - 0x014F - Header
//! 0x4000 - 0x7FFF - ROM Bank N (switchable)
//! 0xA000 - 0xBFFF - RAM

pub mod header;
pub mod licensee;
mod mbc;
pub mod rom_type;

use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};

use self::header::RomHeader;
use self::mbc::{MappedRamOrRtc, MemoryBankController, RamBank, RomBank};

#[derive(Serialize, Deserialize)]
pub struct Cartridge {
    pub header: RomHeader,
    rom_banks: Vec<RomBank>,
    ram_banks: Vec<RamBank>,
    mbc: MemoryBankController,
}

impl Cartridge {
    /// Load a ROM from file
    pub fn load(path: &Path) -> Result<Cartridge, Box<dyn Error>> {
        let mut f = File::open(path)?;
        println!("Loading file {}", path.display());

        let mut rom_banks = Vec::new();

        // Read data for bank 0
        let mut rom_bank0 = RomBank::new();
        let mut n = f.read(rom_bank0.as_mut())?;

        let header = RomHeader::build(rom_bank0.as_ref())?;

        // Check checksum
        let checksum = (0x0134..=0x014C).fold(0u8, |acc, address| {
            acc.wrapping_sub(rom_bank0[address]).wrapping_sub(1)
        });
        if checksum != header.checksum {
            return Err("Invalid checksum".into());
        }

        rom_banks.push(rom_bank0);

        let ram_banks: Vec<RamBank> = (0..header.get_n_ram_banks())
            .map(|_| RamBank::new())
            .collect();

        // Read next banks
        while n != 0 {
            let mut bank = RomBank::new();
            n = f.read(bank.as_mut())?;
            rom_banks.push(bank);
        }

        let mbc = MemoryBankController::new(header.cart_type, 2 << header.rom_size);
        Ok(Cartridge {
            header,
            rom_banks,
            ram_banks,
            mbc,
        })
    }

    fn has_ram(&self) -> bool {
        match self.mbc {
            MemoryBankController::Mbc2(_) => true, // Mbc2 has internal ram
            _ => !self.ram_banks.is_empty(),
        }
    }

    /// Reading from the cartridge has 3 cases:
    /// 1. Reading from ROM bank 0
    /// 2. Reading from ROM Bank 01-7F. Depends on the currently mapped bank.
    /// 3. Reading from cartridge RAM
    pub fn read(&self, address: u16) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom_banks[self.mbc.get_rom_bank_0_idx()][address as usize],
            0x4000..=0x7FFF => {
                self.rom_banks[self.mbc.get_rom_bank_n_idx()][(address - 0x4000) as usize]
            }
            0xA000..=0xBFFF => {
                if self.has_ram() && self.mbc.ram_area_is_enabled() {
                    use MemoryBankController as mbce;
                    match &self.mbc {
                        mbce::NoMbc => self.ram_banks[0][(address - 0xA000) as usize],
                        mbce::Mbc1(mbc1) => {
                            let ram_bank_idx = mbc1.ram_bank_number as usize;
                            self.ram_banks[ram_bank_idx][(address - 0xA000) as usize]
                        }
                        mbce::Mbc2(mbc2) => mbc2.ram_read(address),
                        mbce::Mbc3(mbc3) => match mbc3.mapped_ram_area {
                            MappedRamOrRtc::Ram(i) => {
                                self.ram_banks[i as usize][(address - 0xA000) as usize]
                            }
                            _ => mbc3.rtc.borrow_mut().read_register(mbc3.mapped_ram_area),
                        },
                    }
                } else {
                    0xFF // open bus data
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x7FFF => self.mbc.write(address, value),
            0xA000..=0xBFFF => {
                if self.has_ram() && self.mbc.ram_area_is_enabled() {
                    use MemoryBankController as mbce;
                    match &mut self.mbc {
                        mbce::NoMbc => self.ram_banks[0][(address - 0xA000) as usize] = value,
                        mbce::Mbc1(mbc1) => {
                            let ram_bank_idx = mbc1.ram_bank_number as usize;
                            self.ram_banks[ram_bank_idx][(address - 0xA000) as usize] = value;
                        }
                        mbce::Mbc2(mbc2) => mbc2.ram_write(address, value),
                        mbce::Mbc3(mbc3) => match mbc3.mapped_ram_area {
                            MappedRamOrRtc::Ram(i) => {
                                self.ram_banks[i as usize][(address - 0xA000) as usize] = value
                            }
                            _ => mbc3
                                .rtc
                                .borrow_mut()
                                .write_register(mbc3.mapped_ram_area, value),
                        },
                    }
                }
            }
            _ => unreachable!(),
        };
    }
}

#[cfg(test)]
pub(crate) mod test_utils {
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    pub struct TestRom {
        pub path: PathBuf,
    }

    impl TestRom {
        pub fn from_op_codes(path: &str, op_codes: &[u8]) -> Self {
            let mut path_buffer = PathBuf::new();
            path_buffer.push(path);

            let mut rom = vec![0u8; 0x150];

            // Put opcodes at the entry point (0x100).
            for (i, &b) in op_codes.iter().enumerate() {
                rom[0x0100 + i] = b;
            }

            // Compute header checksum
            let checksum: u8 = (0x0134..=0x014C)
                .fold(0u8, |acc, addr| acc.wrapping_sub(rom[addr]).wrapping_sub(1));
            rom[0x014D] = checksum;

            // Create file
            let mut file = fs::File::create(&path_buffer).unwrap();
            file.write_all(&rom).unwrap();

            Self { path: path_buffer }
        }

        pub fn new(path: &str) -> Self {
            let mut path_buffer = PathBuf::new();
            path_buffer.push(path);

            let mut rom = vec![0u8; 0x150];

            // Compute header checksum
            let checksum: u8 = (0x0134..=0x014C)
                .fold(0u8, |acc, addr| acc.wrapping_sub(rom[addr]).wrapping_sub(1));
            rom[0x014D] = checksum;

            // Create file
            let mut file = fs::File::create(&path_buffer).unwrap();
            file.write_all(&rom).unwrap();

            Self { path: path_buffer }
        }
    }

    impl Drop for TestRom {
        fn drop(&mut self) {
            if self.path.exists() {
                let _ = fs::remove_file(&self.path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization() {
        let filename = "./TEST_CART_SERDE.gb";
        let rom = test_utils::TestRom::new(filename);
        let mut cartridge = Cartridge::load(&rom.path).unwrap();
        cartridge.header.lic_code = 7;
        cartridge.rom_banks.push(RomBank::new());
        cartridge.ram_banks.push(RamBank::new());
        cartridge.ram_banks[0][50] = 120;

        let serialized = rmp_serde::to_vec(&cartridge).unwrap();
        let deserialized: Cartridge = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(cartridge.header.lic_code, deserialized.header.lic_code);
        assert_eq!(cartridge.rom_banks.len(), deserialized.rom_banks.len());
        assert_eq!(cartridge.ram_banks[0][50], deserialized.ram_banks[0][50]);
    }
}
