// Memory Bank Controllers (MBC) for Game Boy cartridges

pub mod mbc3;

use crate::cartridge::MBCType;
pub use mbc3::MBC3;

pub trait WritableMemory {
    fn write(&mut self, address: usize, value: u8);
}

pub trait ReadableMemory {
    fn read(&self, address: usize) -> u8;
}

pub trait MBC: WritableMemory + ReadableMemory {
    /// Create an MBC from raw ROM data.
    /// The implementation should parse the ROM header and initialize
    /// the appropriate number of ROM/RAM banks.
    fn from_rom(rom_data: &[u8]) -> Self
    where
        Self: Sized;

    /// Write directly to ROM for testing purposes.
    /// This bypasses normal MBC behavior where ROM writes go to control registers.
    fn write_rom(&mut self, address: usize, value: u8);
}

/// Factory function to create the appropriate MBC from ROM data
pub fn create_mbc_from_rom(rom_data: &[u8], mbc_type: MBCType) -> Result<Box<dyn MBC>, String> {
    match mbc_type {
        MBCType::NoMBC => {
            // Simple ROM-only cartridge (max 32KB)
            if rom_data.len() > 0x8000 {
                return Err("NoMBC cartridges cannot exceed 32KB".to_string());
            }
            // For now, we'll use MBC3 as a fallback since NoMBC/MBC0 isn't fully implemented
            Ok(Box::new(MBC3::from_rom(rom_data)))
        }
        MBCType::MBC1 => {
            // MBC1 not yet implemented, use MBC3 as fallback
            Ok(Box::new(MBC3::from_rom(rom_data)))
        }
        MBCType::MBC3 => Ok(Box::new(MBC3::from_rom(rom_data))),
        MBCType::MBC2 | MBCType::MBC5 => {
            Err(format!("MBC type {:?} not yet implemented", mbc_type))
        }
        MBCType::Unknown(code) => Err(format!("Unknown cartridge type: 0x{:02X}", code)),
    }
}

pub struct MBC0 {
    rom: [u8; 0x8000],
}

pub struct MBC1 {
    rom_banks: [[u8; 0x2000]; 8],
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Create a minimal test ROM with the specified MBC type
    fn create_test_rom(size: usize, mbc_byte: u8) -> Vec<u8> {
        let mut rom = vec![0u8; size.max(0x150)];
        rom[0x0147] = mbc_byte; // Set MBC type byte
        rom
    }

    #[test]
    fn test_create_mbc3_from_rom() {
        let rom = create_test_rom(0x8000, 0x10); // MBC3
        let mbc = create_mbc_from_rom(&rom, MBCType::MBC3);

        assert!(mbc.is_ok());
    }

    #[test]
    fn test_create_mbc1_fallback_to_mbc3() {
        let rom = create_test_rom(0x8000, 0x01); // MBC1
        let mbc = create_mbc_from_rom(&rom, MBCType::MBC1);

        // Should succeed (falls back to MBC3)
        assert!(mbc.is_ok());
    }

    #[test]
    fn test_create_no_mbc_fallback() {
        let rom = create_test_rom(0x8000, 0x00); // No MBC
        let mbc = create_mbc_from_rom(&rom, MBCType::NoMBC);

        // Should succeed (falls back to MBC3)
        assert!(mbc.is_ok());
    }

    #[test]
    fn test_create_no_mbc_too_large() {
        let rom = create_test_rom(0x10000, 0x00); // 64KB > 32KB limit
        let mbc = create_mbc_from_rom(&rom, MBCType::NoMBC);

        assert!(mbc.is_err());
        let err = mbc.err().unwrap();
        assert_eq!(err, "NoMBC cartridges cannot exceed 32KB");
    }

    #[test]
    fn test_create_mbc2_not_implemented() {
        let rom = create_test_rom(0x8000, 0x05); // MBC2
        let mbc = create_mbc_from_rom(&rom, MBCType::MBC2);

        assert!(mbc.is_err());
        let err = mbc.err().unwrap();
        assert!(err.contains("not yet implemented"));
    }

    #[test]
    fn test_create_mbc5_not_implemented() {
        let rom = create_test_rom(0x8000, 0x19); // MBC5
        let mbc = create_mbc_from_rom(&rom, MBCType::MBC5);

        assert!(mbc.is_err());
        let err = mbc.err().unwrap();
        assert!(err.contains("not yet implemented"));
    }

    #[test]
    fn test_create_unknown_mbc() {
        let rom = create_test_rom(0x8000, 0xFF);
        let mbc = create_mbc_from_rom(&rom, MBCType::Unknown(0xFF));

        assert!(mbc.is_err());
        let err = mbc.err().unwrap();
        assert!(err.contains("Unknown cartridge type: 0xFF"));
    }
}
