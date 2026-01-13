use crate::mmu::{LCDCRegister, PaletteData, STATRegister};

pub enum GpuEvent {
    None,
    LCD,
    VBlank,
}

pub struct VRAM {
    memory: [Box<[u8; 0x2000]>; 2],
    oam: Box<[u8; 0xA0]>,
    ticks: u64,
    /// VRAM Bank Select (GBC only): false = Bank 0, true = Bank 1
    vbk: bool,
    // LCD Control Registers
    pub lcdc: LCDCRegister, // 0xFF40 - LCD Control
    pub stat: STATRegister, // 0xFF41 - LCD Status
    pub scy: u8,            // 0xFF42 - Scroll Y
    pub scx: u8,            // 0xFF43 - Scroll X
    pub ly: u8,             // 0xFF44 - LCD Y coordinate (read-only)
    pub lyc: u8,            // 0xFF45 - LY Compare
    pub bgp: PaletteData,   // 0xFF47 - Background Palette
    pub obp0: PaletteData,  // 0xFF48 - Object Palette 0
    pub obp1: PaletteData,  // 0xFF49 - Object Palette 1
    pub wy: u8,             // 0xFF4A - Window Y Position
    pub wx: u8,             // 0xFF4B - Window X Position
}

impl Default for VRAM {
    fn default() -> Self {
        Self::new()
    }
}

impl VRAM {
    pub fn new() -> VRAM {
        VRAM {
            memory: [Box::new([0u8; 0x2000]), Box::new([0u8; 0x2000])],
            oam: Box::new([0u8; 0xA0]),
            ticks: 0,
            vbk: false,
            lcdc: LCDCRegister::new(),  // $FF40 = $91
            stat: STATRegister::new(),
            scy: 0x00,   // $FF42 - Scroll Y
            scx: 0x00,   // $FF43 - Scroll X
            ly: 0,
            lyc: 0x00,   // $FF45 - LY Compare
            bgp: PaletteData::with_value(0xFC),   // $FF47 - Background Palette
            obp0: PaletteData::with_value(0xFF),  // $FF48 - Object Palette 0
            obp1: PaletteData::with_value(0xFF),  // $FF49 - Object Palette 1
            wy: 0x00,    // $FF4A - Window Y Position
            wx: 0x00,    // $FF4B - Window X Position
        }
    }

    pub fn go(&mut self, ticks: u64) -> GpuEvent {
        self.ticks += ticks;
        GpuEvent::None
    }

    pub fn read(&self, address: usize) -> u8 {
        let address = address & 0x1FFF;
        let bank = if self.vbk { 1 } else { 0 };
        self.memory[bank][address]
    }

    pub fn write(&mut self, address: usize, value: u8) {
        let address = address & 0x1FFF;
        let bank = if self.vbk { 1 } else { 0 };
        self.memory[bank][address] = value;
    }

    pub fn subscript(&mut self, index: usize) -> &mut u8 {
        let bank = if self.vbk { 1 } else { 0 };
        &mut self.memory[bank][index]
    }

    /// Set VRAM bank select (GBC only)
    /// Bit 0: Bank selection (0 = Bank 0, 1 = Bank 1)
    pub fn set_vbk(&mut self, value: u8) {
        self.vbk = (value & 0x01) != 0;
    }

    /// Get VRAM bank select register
    pub fn get_vbk(&self) -> u8 {
        if self.vbk {
            0x01
        } else {
            0x00
        }
    }
}
