// Memory Bank Controllers (MBC) for Game Boy cartridges

pub mod mbc3;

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

pub struct MBC0 {
    rom: [u8; 0x8000],
}

pub struct MBC1 {
    rom_banks: [[u8; 0x2000]; 8],
}
