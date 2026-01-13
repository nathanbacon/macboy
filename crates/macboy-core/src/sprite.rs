/// Sprite attribute flags from byte 3 (0xFE03) of each OAM entry
/// These occupy the upper nibble (bits 4-7)
#[derive(Debug, Default, Clone, Copy)]
pub struct SpriteFlags {
    /// Bit 7: BG/Window over OBJ (0=No, 1=BG and Window colors 1-3 over OBJ)
    pub priority: bool,
    /// Bit 6: Y flip (0=Normal, 1=Vertically mirrored)
    pub y_flip: bool,
    /// Bit 5: X flip (0=Normal, 1=Horizontally mirrored)
    pub x_flip: bool,
    /// Bit 4: Palette number (DMG: 0=OBP0, 1=OBP1)
    pub palette: u8,
    /// Bit 3: Character bank (CGB only) (0=Bank 0, 1=Bank 1)
    pub bank: u8,
    // Bit 0-2: Which of 8 palettes to use (CGB only) (0 - 7)
    pub cgb_palette: u8, // CGB only (0=Palette 0, 1=Palette 1)
}

impl SpriteFlags {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse flags from the raw byte value
    pub fn from_byte(value: u8) -> Self {
        SpriteFlags {
            priority: value & 0x80 != 0,
            y_flip: value & 0x40 != 0,
            x_flip: value & 0x20 != 0,
            palette: (value >> 4) & 0x01,
            bank: (value >> 3) & 0x01, // CGB only
            cgb_palette: (value & 0x07), // CGB only
        }
    }

    /// Convert flags back to raw byte value
    pub fn to_byte(&self) -> u8 {
        let mut value = 0u8;
        if self.priority { value |= 0x80; }
        if self.y_flip { value |= 0x40; }
        if self.x_flip { value |= 0x20; }
        value |= (self.palette & 0x01) << 4;
        value |= (self.bank & 0x01) << 3;      // CGB only
        value |= self.cgb_palette & 0x07;       // CGB only
        value
    }
}

#[derive(Debug)]
pub struct Sprite {
    pub y: u8,          // 0xFE00
    pub x: u8,          // 0xFE01
    pub tile_number: u8, // 0xFE02
    pub flags: SpriteFlags, // 0xFE03 (upper nibble)
}

impl Default for Sprite {
    fn default() -> Self {
        Self::new()
    }
}

impl Sprite {
    pub fn new() -> Sprite {
        Sprite {
            x: 0,
            y: 0,
            tile_number: 0,
            flags: SpriteFlags::new(),
        }
    }

    pub fn write_sprite_address(&mut self, address: usize, value: u8) {
        let address = address % 4;
        match address {
            0 => self.y = value,
            1 => self.x = value,
            2 => self.tile_number = value,
            3 => self.flags = SpriteFlags::from_byte(value),
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sprite_flags_from_byte_all_clear() {
        let flags = SpriteFlags::from_byte(0x00);
        assert!(!flags.priority);
        assert!(!flags.y_flip);
        assert!(!flags.x_flip);
        assert_eq!(flags.palette, 0);
        assert_eq!(flags.bank, 0);
        assert_eq!(flags.cgb_palette, 0);
    }

    #[test]
    fn test_sprite_flags_from_byte_all_set() {
        let flags = SpriteFlags::from_byte(0xFF);
        assert!(flags.priority);      // bit 7
        assert!(flags.y_flip);        // bit 6
        assert!(flags.x_flip);        // bit 5
        assert_eq!(flags.palette, 1); // bit 4
        assert_eq!(flags.bank, 1);    // bit 3
        assert_eq!(flags.cgb_palette, 7); // bits 0-2
    }

    #[test]
    fn test_sprite_flags_from_byte_individual_bits() {
        // Priority only (bit 7)
        let flags = SpriteFlags::from_byte(0x80);
        assert!(flags.priority);
        assert!(!flags.y_flip);
        assert!(!flags.x_flip);
        assert_eq!(flags.palette, 0);
        
        // Y flip only (bit 6)
        let flags = SpriteFlags::from_byte(0x40);
        assert!(!flags.priority);
        assert!(flags.y_flip);
        
        // X flip only (bit 5)
        let flags = SpriteFlags::from_byte(0x20);
        assert!(flags.x_flip);
        
        // Palette 1 (bit 4)
        let flags = SpriteFlags::from_byte(0x10);
        assert_eq!(flags.palette, 1);
        
        // Bank 1 (bit 3, CGB only)
        let flags = SpriteFlags::from_byte(0x08);
        assert_eq!(flags.bank, 1);
        
        // CGB palette 5 (bits 0-2)
        let flags = SpriteFlags::from_byte(0x05);
        assert_eq!(flags.cgb_palette, 5);
    }

    #[test]
    fn test_sprite_flags_to_byte_roundtrip() {
        // Test that from_byte -> to_byte produces the same value
        for byte in [0x00, 0xFF, 0x80, 0x40, 0x20, 0x10, 0x08, 0x07, 0xF8, 0x55, 0xAA] {
            let flags = SpriteFlags::from_byte(byte);
            assert_eq!(flags.to_byte(), byte, "Roundtrip failed for 0x{:02X}", byte);
        }
    }

    #[test]
    fn test_sprite_flags_to_byte_manual() {
        let flags = SpriteFlags {
            priority: true,
            y_flip: false,
            x_flip: true,
            palette: 1,
            bank: 0,
            cgb_palette: 3,
        };
        // priority=0x80, x_flip=0x20, palette=0x10, cgb_palette=0x03
        // 0x80 | 0x20 | 0x10 | 0x03 = 0xB3
        assert_eq!(flags.to_byte(), 0xB3);
    }

    #[test]
    fn test_sprite_flags_cgb_palette_range() {
        // CGB palette should be 0-7 (3 bits)
        for palette in 0..=7 {
            let flags = SpriteFlags::from_byte(palette);
            assert_eq!(flags.cgb_palette, palette);
        }
    }

    #[test]
    fn test_sprite_write_flags() {
        let mut sprite = Sprite::new();
        sprite.write_sprite_address(3, 0xE5); // priority, y_flip, x_flip, cgb_palette=5
        
        assert!(sprite.flags.priority);
        assert!(sprite.flags.y_flip);
        assert!(sprite.flags.x_flip);
        assert_eq!(sprite.flags.palette, 0);
        assert_eq!(sprite.flags.cgb_palette, 5);
    }
}
