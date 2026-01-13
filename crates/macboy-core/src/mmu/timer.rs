/// Timer Control (TAC) register at 0xFF07
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerControl {
    /// Timer frequency select (bits 0-1)
    /// 00: 4096 Hz, 01: 262144 Hz, 10: 65536 Hz, 11: 16384 Hz
    pub timer_select: u8,
    /// Timer enable flag (bit 2)
    /// false = stopped, true = started
    pub timer_started: bool,
}

impl Default for TimerControl {
    fn default() -> Self {
        Self::new()
    }
}

impl TimerControl {
    pub fn new() -> Self {
        TimerControl {
            timer_select: 0,
            timer_started: false,
        }
    }

    pub fn from_byte(value: u8) -> Self {
        TimerControl {
            timer_select: value & 0b11,
            timer_started: (value & 0b100) != 0,
        }
    }

    pub fn to_byte(&self) -> u8 {
        let mut value = self.timer_select & 0b11;
        if self.timer_started {
            value |= 0b100;
        }
        value
    }
}
