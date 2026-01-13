/// LCD Mode for STAT register
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LCDMode {
    /// Mode 0: H-Blank - CPU can access VRAM
    HBlank = 0,
    /// Mode 1: V-Blank - CPU can access VRAM
    VBlank = 1,
    /// Mode 2: OAM Search - OAM in use by LCD controller
    OAMSearch = 2,
    /// Mode 3: Drawing - Both OAM and VRAM in use by LCD controller
    Drawing = 3,
}

/// LCDC register at 0xFF40 - LCD Control
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LCDCRegister {
    /// LCD & PPU enable (bit 7) - 0=Off, 1=On
    pub lcd_enable: bool,
    /// Window tile map area (bit 6) - 0=9800-9BFF, 1=9C00-9FFF
    pub window_tile_map: bool,
    /// Window enable (bit 5) - 0=Off, 1=On
    pub window_enable: bool,
    /// BG & Window tile data area (bit 4) - 0=8800-97FF, 1=8000-8FFF
    pub bg_window_tile_data: bool,
    /// BG tile map area (bit 3) - 0=9800-9BFF, 1=9C00-9FFF
    pub bg_tile_map: bool,
    /// OBJ size (bit 2) - 0=8x8, 1=8x16
    pub obj_size: bool,
    /// OBJ enable (bit 1) - 0=Off, 1=On
    pub obj_enable: bool,
    /// BG & Window enable/priority (bit 0) - 0=Off, 1=On
    pub bg_window_enable: bool,
}

impl Default for LCDCRegister {
    fn default() -> Self {
        Self::new()
    }
}

impl LCDCRegister {
    pub fn new() -> Self {
        // Initial value: $91 = 0b10010001
        LCDCRegister {
            lcd_enable: true,              // bit 7 = 1
            window_tile_map: false,        // bit 6 = 0
            window_enable: false,          // bit 5 = 0
            bg_window_tile_data: true,     // bit 4 = 1 (8000-8FFF)
            bg_tile_map: false,            // bit 3 = 0
            obj_size: false,               // bit 2 = 0 (8x8)
            obj_enable: false,             // bit 1 = 0
            bg_window_enable: true,        // bit 0 = 1
        }
    }

    pub fn to_byte(&self) -> u8 {
        let mut value = 0u8;
        if self.lcd_enable {
            value |= 0b1000_0000;
        }
        if self.window_tile_map {
            value |= 0b0100_0000;
        }
        if self.window_enable {
            value |= 0b0010_0000;
        }
        if self.bg_window_tile_data {
            value |= 0b0001_0000;
        }
        if self.bg_tile_map {
            value |= 0b0000_1000;
        }
        if self.obj_size {
            value |= 0b0000_0100;
        }
        if self.obj_enable {
            value |= 0b0000_0010;
        }
        if self.bg_window_enable {
            value |= 0b0000_0001;
        }
        value
    }

    pub fn from_byte(&mut self, value: u8) {
        self.lcd_enable = (value & 0b1000_0000) != 0;
        self.window_tile_map = (value & 0b0100_0000) != 0;
        self.window_enable = (value & 0b0010_0000) != 0;
        self.bg_window_tile_data = (value & 0b0001_0000) != 0;
        self.bg_tile_map = (value & 0b0000_1000) != 0;
        self.obj_size = (value & 0b0000_0100) != 0;
        self.obj_enable = (value & 0b0000_0010) != 0;
        self.bg_window_enable = (value & 0b0000_0001) != 0;
    }
}

/// STAT register at 0xFF41 - LCD Status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct STATRegister {
    /// Current LCD mode (bits 0-1, read-only)
    pub mode: LCDMode,
    /// Mode 0 H-Blank Interrupt Enable (bit 3)
    pub mode0_interrupt: bool,
    /// Mode 1 V-Blank Interrupt Enable (bit 4)
    pub mode1_interrupt: bool,
    /// Mode 2 OAM Interrupt Enable (bit 5)
    pub mode2_interrupt: bool,
    /// LYC=LY Interrupt Enable (bit 6)
    pub lyc_interrupt: bool,
}

impl Default for STATRegister {
    fn default() -> Self {
        Self::new()
    }
}

impl STATRegister {
    pub fn new() -> Self {
        STATRegister {
            mode: LCDMode::OAMSearch,
            mode0_interrupt: false,
            mode1_interrupt: false,
            mode2_interrupt: false,
            lyc_interrupt: false,
        }
    }

    pub fn to_byte(&self, ly: u8, lyc: u8) -> u8 {
        let mut value = (self.mode as u8) & 0b11;
        // Bit 2: LYC=LY Coincidence Flag (computed)
        if ly == lyc {
            value |= 0b0000_0100;
        }
        if self.mode0_interrupt {
            value |= 0b0000_1000;
        }
        if self.mode1_interrupt {
            value |= 0b0001_0000;
        }
        if self.mode2_interrupt {
            value |= 0b0010_0000;
        }
        if self.lyc_interrupt {
            value |= 0b0100_0000;
        }
        value
    }

    pub fn from_byte(&mut self, value: u8) {
        // Mode bits (0-1) are read-only, don't update them
        // Bit 2 (coincidence flag) is read-only, computed from LY==LYC
        self.mode0_interrupt = (value & 0b0000_1000) != 0;
        self.mode1_interrupt = (value & 0b0001_0000) != 0;
        self.mode2_interrupt = (value & 0b0010_0000) != 0;
        self.lyc_interrupt = (value & 0b0100_0000) != 0;
    }

    pub fn set_mode(&mut self, mode: LCDMode) {
        self.mode = mode;
    }
}
