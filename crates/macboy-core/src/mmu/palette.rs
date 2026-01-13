/// Palette data - used for BGP (0xFF47), OBP0 (0xFF48), and OBP1 (0xFF49)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteData {
    pub dot_0: u8, // bits 0-1
    pub dot_1: u8, // bits 2-3
    pub dot_2: u8, // bits 4-5
    pub dot_3: u8, // bits 6-7
}

impl Default for PaletteData {
    fn default() -> Self {
        Self::new()
    }
}

impl PaletteData {
    pub fn new() -> Self {
        PaletteData {
            dot_0: 0,
            dot_1: 0,
            dot_2: 0,
            dot_3: 0,
        }
    }

    pub fn with_value(value: u8) -> Self {
        let mut palette = Self::new();
        palette.from_byte(value);
        palette
    }

    pub fn to_byte(&self) -> u8 {
        (self.dot_0 & 0b11)
            | ((self.dot_1 & 0b11) << 2)
            | ((self.dot_2 & 0b11) << 4)
            | ((self.dot_3 & 0b11) << 6)
    }

    pub fn from_byte(&mut self, value: u8) {
        self.dot_0 = value & 0b11;
        self.dot_1 = (value >> 2) & 0b11;
        self.dot_2 = (value >> 4) & 0b11;
        self.dot_3 = (value >> 6) & 0b11;
    }
}
