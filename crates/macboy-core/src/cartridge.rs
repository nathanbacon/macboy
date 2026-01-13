#![allow(dead_code)]

use serde::Serialize;

// Re-export MBC traits and types
pub use crate::mbc::{ReadableMemory, WritableMemory, MBC};

pub struct Catridge<T: MBC> {
    mbc: T,
}

impl<T: MBC> Catridge<T> {
    pub fn new(mbc: T) -> Catridge<T> {
        Catridge { mbc }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct CartridgeHeader {
    pub title: String,
    pub mbc_type: MBCType,
    pub rom_size: u32,
    pub ram_size: u32,
    pub checksum_valid: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub enum MBCType {
    NoMBC,
    MBC1,
    MBC2,
    MBC3,
    MBC5,
    Unknown(u8),
}

impl CartridgeHeader {
    /// Parse cartridge header from ROM data
    pub fn parse(rom: &[u8]) -> Result<Self, String> {
        if rom.len() < 0x150 {
            return Err("ROM too small to contain valid header".to_string());
        }

        // Extract title (0x0134-0x0143, null-terminated)
        let title_bytes = &rom[0x0134..=0x0143];
        let title_end = title_bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(title_bytes.len());
        let title = String::from_utf8_lossy(&title_bytes[..title_end]).to_string();

        // Parse MBC type (0x0147)
        let cart_type = rom[0x0147];
        let mbc_type = match cart_type {
            0x00 => MBCType::NoMBC,
            0x01..=0x03 => MBCType::MBC1,
            0x05..=0x06 => MBCType::MBC2,
            0x0F..=0x13 => MBCType::MBC3,
            0x19..=0x1E => MBCType::MBC5,
            _ => MBCType::Unknown(cart_type),
        };

        // Parse ROM size (0x0148)
        let rom_size_code = rom[0x0148];
        let rom_size = match rom_size_code {
            0x00..=0x08 => 32 * 1024 * (1 << rom_size_code),
            _ => return Err(format!("Invalid ROM size code: 0x{:02X}", rom_size_code)),
        };

        // Parse RAM size (0x0149)
        let ram_size_code = rom[0x0149];
        let ram_size = match ram_size_code {
            0x00 => 0,
            0x01 => 2 * 1024,   // Unused (documented as 2KB)
            0x02 => 8 * 1024,   // 8KB
            0x03 => 32 * 1024,  // 32KB (4 banks of 8KB)
            0x04 => 128 * 1024, // 128KB (16 banks)
            0x05 => 64 * 1024,  // 64KB (8 banks)
            _ => return Err(format!("Invalid RAM size code: 0x{:02X}", ram_size_code)),
        };

        // Verify header checksum (0x014D)
        let mut checksum: u8 = 0;
        for &byte in &rom[0x0134..=0x014C] {
            checksum = checksum.wrapping_sub(byte).wrapping_sub(1);
        }
        let checksum_valid = checksum == rom[0x014D];

        Ok(CartridgeHeader {
            title,
            mbc_type,
            rom_size,
            ram_size,
            checksum_valid,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create a minimal valid ROM with a header
    fn create_test_rom(
        title: &str,
        cart_type: u8,
        rom_size_code: u8,
        ram_size_code: u8,
    ) -> Vec<u8> {
        let mut rom = vec![0u8; 0x150];

        // Set title at 0x0134-0x0143
        let title_bytes = title.as_bytes();
        for (i, &byte) in title_bytes.iter().take(16).enumerate() {
            rom[0x0134 + i] = byte;
        }

        // Set cartridge type at 0x0147
        rom[0x0147] = cart_type;

        // Set ROM size at 0x0148
        rom[0x0148] = rom_size_code;

        // Set RAM size at 0x0149
        rom[0x0149] = ram_size_code;

        // Calculate and set header checksum at 0x014D
        let mut checksum: u8 = 0;
        for &byte in &rom[0x0134..=0x014C] {
            checksum = checksum.wrapping_sub(byte).wrapping_sub(1);
        }
        rom[0x014D] = checksum;

        rom
    }

    #[test]
    fn test_parse_valid_rom_no_mbc() {
        let rom = create_test_rom("TETRIS", 0x00, 0x00, 0x00);
        let header = CartridgeHeader::parse(&rom).unwrap();

        assert_eq!(header.title, "TETRIS");
        assert_eq!(header.mbc_type, MBCType::NoMBC);
        assert_eq!(header.rom_size, 32 * 1024); // 32KB
        assert_eq!(header.ram_size, 0);
        assert!(header.checksum_valid);
    }

    #[test]
    fn test_parse_mbc1_rom() {
        let rom = create_test_rom("POKEMON RED", 0x01, 0x05, 0x03);
        let header = CartridgeHeader::parse(&rom).unwrap();

        assert_eq!(header.title, "POKEMON RED");
        assert_eq!(header.mbc_type, MBCType::MBC1);
        assert_eq!(header.rom_size, 1024 * 1024); // 1MB
        assert_eq!(header.ram_size, 32 * 1024); // 32KB
        assert!(header.checksum_valid);
    }

    #[test]
    fn test_parse_mbc3_rom() {
        let rom = create_test_rom("ZELDA", 0x10, 0x04, 0x02);
        let header = CartridgeHeader::parse(&rom).unwrap();

        assert_eq!(header.title, "ZELDA");
        assert_eq!(header.mbc_type, MBCType::MBC3);
        assert_eq!(header.rom_size, 512 * 1024); // 512KB
        assert_eq!(header.ram_size, 8 * 1024); // 8KB
        assert!(header.checksum_valid);
    }

    #[test]
    fn test_parse_invalid_checksum() {
        let mut rom = create_test_rom("TEST", 0x00, 0x00, 0x00);
        rom[0x014D] = 0xFF; // Corrupt checksum

        let header = CartridgeHeader::parse(&rom).unwrap();
        assert!(!header.checksum_valid);
    }

    #[test]
    fn test_parse_rom_too_small() {
        let rom = vec![0u8; 0x100]; // Too small
        let result = CartridgeHeader::parse(&rom);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "ROM too small to contain valid header");
    }

    #[test]
    fn test_parse_invalid_rom_size_code() {
        let mut rom = create_test_rom("TEST", 0x00, 0x09, 0x00);

        // Recalculate checksum after changing ROM size code
        let mut checksum: u8 = 0;
        for &byte in &rom[0x0134..=0x014C] {
            checksum = checksum.wrapping_sub(byte).wrapping_sub(1);
        }
        rom[0x014D] = checksum;

        let result = CartridgeHeader::parse(&rom);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid ROM size code"));
    }

    #[test]
    fn test_parse_invalid_ram_size_code() {
        let mut rom = create_test_rom("TEST", 0x00, 0x00, 0x06);

        // Recalculate checksum
        let mut checksum: u8 = 0;
        for &byte in &rom[0x0134..=0x014C] {
            checksum = checksum.wrapping_sub(byte).wrapping_sub(1);
        }
        rom[0x014D] = checksum;

        let result = CartridgeHeader::parse(&rom);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid RAM size code"));
    }

    #[test]
    fn test_parse_null_terminated_title() {
        let mut rom = create_test_rom("SHORT", 0x00, 0x00, 0x00);
        rom[0x0134 + 5] = 0; // Add null terminator after "SHORT"
        rom[0x0134 + 6] = b'X'; // Add garbage after null

        // Recalculate checksum
        let mut checksum: u8 = 0;
        for &byte in &rom[0x0134..=0x014C] {
            checksum = checksum.wrapping_sub(byte).wrapping_sub(1);
        }
        rom[0x014D] = checksum;

        let header = CartridgeHeader::parse(&rom).unwrap();
        assert_eq!(header.title, "SHORT"); // Should stop at null
    }

    #[test]
    fn test_parse_unknown_mbc_type() {
        let rom = create_test_rom("TEST", 0xFF, 0x00, 0x00);
        let header = CartridgeHeader::parse(&rom).unwrap();

        assert_eq!(header.mbc_type, MBCType::Unknown(0xFF));
    }

    #[test]
    fn test_parse_various_ram_sizes() {
        let test_cases = vec![
            (0x00, 0),          // No RAM
            (0x01, 2 * 1024),   // 2KB
            (0x02, 8 * 1024),   // 8KB
            (0x03, 32 * 1024),  // 32KB
            (0x04, 128 * 1024), // 128KB
            (0x05, 64 * 1024),  // 64KB
        ];

        for (ram_code, expected_size) in test_cases {
            let rom = create_test_rom("TEST", 0x00, 0x00, ram_code);
            let header = CartridgeHeader::parse(&rom).unwrap();
            assert_eq!(header.ram_size, expected_size);
        }
    }
}
