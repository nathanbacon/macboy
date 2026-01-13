/// Interrupt Enable (IE) register at 0xFFFF
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptEnable {
    /// V-Blank Interrupt Enable (bit 0)
    pub vblank: bool,
    /// LCD STAT Interrupt Enable (bit 1)
    pub lcd_stat: bool,
    /// Timer Interrupt Enable (bit 2)
    pub timer: bool,
    /// Serial Interrupt Enable (bit 3)
    pub serial: bool,
    /// Joypad Interrupt Enable (bit 4)
    pub joypad: bool,
}

impl Default for InterruptEnable {
    fn default() -> Self {
        Self::new()
    }
}

impl InterruptEnable {
    pub fn new() -> Self {
        InterruptEnable {
            vblank: false,
            lcd_stat: false,
            timer: false,
            serial: false,
            joypad: false,
        }
    }

    pub fn to_byte(&self) -> u8 {
        let mut value = 0;
        if self.vblank {
            value |= 0b0000_0001;
        }
        if self.lcd_stat {
            value |= 0b0000_0010;
        }
        if self.timer {
            value |= 0b0000_0100;
        }
        if self.serial {
            value |= 0b0000_1000;
        }
        if self.joypad {
            value |= 0b0001_0000;
        }
        value
    }

    pub fn from_byte(&mut self, value: u8) {
        self.vblank = (value & 0b0000_0001) != 0;
        self.lcd_stat = (value & 0b0000_0010) != 0;
        self.timer = (value & 0b0000_0100) != 0;
        self.serial = (value & 0b0000_1000) != 0;
        self.joypad = (value & 0b0001_0000) != 0;
    }
}
