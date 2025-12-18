use super::interrupt_enable::InterruptEnable;
use super::timer::TimerControl;

/// Hardware registers in the 0xFF00-0xFF7F range
pub struct HardwareRegisters {
    pub p1: u8, // 0xFF00 - Joypad
    pub sb: u8, // 0xFF01 - Serial transfer data
    pub sc: u8, // 0xFF02 - Serial transfer control
    // div (0xFF04) is computed from timer_counter, not stored
    pub tima: u8,            // 0xFF05 - Timer counter
    pub tma: u8,             // 0xFF06 - Timer modulo
    pub tac: TimerControl,   // 0xFF07 - Timer control
    pub key1: u8,            // 0xFF4D - Speed switch (GBC)
    pub hdma1: u8,           // 0xFF51 - HDMA Source High (GBC)
    pub hdma2: u8,           // 0xFF52 - HDMA Source Low (GBC)
    pub hdma3: u8,           // 0xFF53 - HDMA Destination High (GBC)
    pub hdma4: u8,           // 0xFF54 - HDMA Destination Low (GBC)
    pub hdma5: u8,           // 0xFF55 - HDMA Length/Mode/Start (GBC)
    pub rp: u8,              // 0xFF56 - Infrared port (GBC)
    pub svbk: u8,            // 0xFF70 - WRAM bank (GBC)
    pub ie: InterruptEnable, // 0xFFFF - Interrupt Enable
}

impl Default for HardwareRegisters {
    fn default() -> Self {
        Self::new()
    }
}

impl HardwareRegisters {
    pub fn new() -> Self {
        HardwareRegisters {
            p1: 0,
            sb: 0,
            sc: 0,
            tima: 0,
            tma: 0,
            tac: TimerControl::new(),
            key1: 0,
            hdma1: 0,
            hdma2: 0,
            hdma3: 0,
            hdma4: 0,
            hdma5: 0,
            rp: 0,
            svbk: 0,
            ie: InterruptEnable::new(),
        }
    }

    pub fn hdma_destination(&self) -> u16 {
        ((self.hdma3 as u16) << 8 | self.hdma4 as u16) & 0x0FF0
    }

    pub fn hdma_source(&self) -> u16 {
        ((self.hdma1 as u16) << 8 | self.hdma2 as u16) & 0xFFF0
    }
}
