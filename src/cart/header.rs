// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::error::Error;

use serde::{Deserialize, Serialize};

use super::licensee::get_licensee;
use super::rom_type::get_rom_type;

#[derive(Serialize, Deserialize)]
pub struct RomHeader {
    pub entry: [u8; 4],

    #[serde(with = "serde_bytes")]
    pub logo: [u8; 0x30],

    pub title: [u8; 16],
    pub new_lic_code: u16,
    pub sgb_flag: u8,
    pub cart_type: u8,
    pub rom_size: u8,
    pub ram_size: u8,
    pub dest_code: u8,
    pub lic_code: u8,
    pub version: u8,
    pub checksum: u8,
    pub global_checksum: u16,
}

impl RomHeader {
    /// Extract header from ROM bytes vector
    pub fn build(rom: &[u8]) -> Result<RomHeader, Box<dyn Error>> {
        if rom.len() < 0x14F {
            return Err("Invalid cartridge header".into());
        }
        let start = 0x100;

        // u16 in cartridge are big endian!
        let entry = rom[start..start + 4].try_into()?;
        let logo = rom[start + 4..start + 0x34].try_into()?;
        let mut title: [u8; 16] = rom[start + 0x34..start + 0x44].try_into()?;
        let new_lic_code = u16::from_be_bytes([rom[start + 0x44], rom[start + 0x45]]);
        let sgb_flag = rom[start + 0x46];
        let cart_type = rom[start + 0x47];
        let rom_size = rom[start + 0x48];
        let ram_size = rom[start + 0x49];
        let dest_code = rom[start + 0x4A];
        let lic_code = rom[start + 0x4B];
        let version = rom[start + 0x4C];
        let checksum = rom[start + 0x4D];
        let global_checksum = u16::from_be_bytes([rom[start + 0x4E], rom[start + 0x4F]]);

        // Null terminate the title to print string
        title[15] = 0;

        Ok(RomHeader {
            entry,
            logo,
            title,
            new_lic_code,
            sgb_flag,
            cart_type,
            rom_size,
            ram_size,
            dest_code,
            lic_code,
            version,
            checksum,
            global_checksum,
        })
    }

    pub fn display_info(&self, full_info: bool) {
        println!("Cartridge loaded:");
        println!(
            "\tTitle   : {0}",
            String::from_utf8(self.title.to_vec()).unwrap()
        );
        println!("\tType    : {0:?}", get_rom_type(self.cart_type));
        println!("\tROM size: {0}", 32 << self.rom_size);
        println!("\tRAM size: {0}", self.ram_size);
        println!("\tLIC code: {0}", get_licensee(self));
        println!("\tROM vers: {0}", self.version);
        println!("\tChecksum: {0}", self.checksum);

        if full_info {
            println!("\tEntry   : {0:?}", self.entry);
            println!("\tLogo    : {0:?}", self.logo);
            println!("\tSgb_flag: {0}", self.sgb_flag);
            println!("\tdest    : {0}", self.dest_code);
            println!("\tGlobalChecksum: {0}", self.global_checksum);
        }
    }

    pub fn get_n_ram_banks(&self) -> usize {
        match self.ram_size {
            0 => 0,
            1 => unimplemented!("Some unofficial docs say 0x1 represents a 2kb rom bank"),
            2 => 1,
            3 => 4,
            4 => 16,
            5 => 8,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_with_fake_rom() {
        let mut rom = vec![0u8; 0x151];
        let start = 0x100;

        // Fill logo in one go
        rom[start + 4..start + 0x34].fill(0xAA);

        // Table of (offset from start, bytes to insert)
        let fields: &[(usize, &[u8])] = &[
            (0x00, &[0x00, 0xC3, 0x50, 0x01]), // entry
            (0x34, b"TEST_GAME_TITLE"),        // title
            (0x44, &[0x01, 0x02]),             // new licensee code
            (0x46, &[0x03]),                   // SGB flag
            (0x47, &[0x04]),                   // cart type
            (0x48, &[0x05]),                   // ROM size
            (0x49, &[0x06]),                   // RAM size
            (0x4A, &[0x07]),                   // dest code
            (0x4B, &[0x08]),                   // licensee code
            (0x4C, &[0x09]),                   // version
            (0x4D, &[0x0A]),                   // checksum
            (0x4E, &[0x12, 0x34]),             // global checksum
        ];

        // Apply the field values
        for (offset, bytes) in fields {
            rom[start + offset..start + offset + bytes.len()].copy_from_slice(bytes);
        }

        let header = RomHeader::build(&rom).unwrap();

        assert_eq!(header.entry, [0x00, 0xC3, 0x50, 0x01]);
        assert_eq!(header.logo, [0xAA; 0x30]);
        assert_eq!(&header.title[..15], b"TEST_GAME_TITLE");
        assert_eq!(header.new_lic_code, 0x0102);
        assert_eq!(header.sgb_flag, 0x03);
        assert_eq!(header.cart_type, 0x04);
        assert_eq!(header.rom_size, 0x05);
        assert_eq!(header.ram_size, 0x06);
        assert_eq!(header.dest_code, 0x07);
        assert_eq!(header.lic_code, 0x08);
        assert_eq!(header.version, 0x09);
        assert_eq!(header.checksum, 0x0A);
        assert_eq!(header.global_checksum, 0x1234);
    }
}
