use super::{MBC, ReadableMemory, WritableMemory};
use crate::platform_time::{self, Time};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RTCRegister {
    /// RTC Seconds (0x08)
    Seconds,
    /// RTC Minutes (0x09)
    Minutes,
    /// RTC Hours (0x0A)
    Hours,
    /// RTC Day Counter Lower 8 bits (0x0B)
    DayLower,
    /// RTC Day Counter Upper 1 bit + Flags (0x0C)
    DayUpper,
}

impl RTCRegister {
    pub fn from_value(value: u8) -> Option<RTCRegister> {
        match value {
            0x08 => Some(RTCRegister::Seconds),
            0x09 => Some(RTCRegister::Minutes),
            0x0A => Some(RTCRegister::Hours),
            0x0B => Some(RTCRegister::DayLower),
            0x0C => Some(RTCRegister::DayUpper),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RTCRegisters {
    /// Timestamp when RTC was started/initialized
    pub start_timestamp: Time,
    /// RTC Seconds (0-59)
    pub seconds: u8,
    /// RTC Minutes (0-59)
    pub minutes: u8,
    /// RTC Hours (0-23)
    pub hours: u8,
    /// RTC Day Counter Lower 8 bits (0-255)
    pub day_lower: u8,
    /// Most significant bit (Bit 8) of Day Counter
    pub day_upper_bit: bool,
    /// Halt Flag (false=Active, true=Stop Timer)
    pub halt: bool,
    /// Day Counter Carry Bit (true=Counter Overflow)
    pub carry: bool,
}

impl RTCRegisters {
    pub fn new() -> Self {
        RTCRegisters {
            start_timestamp: platform_time::now(),
            seconds: 0,
            minutes: 0,
            hours: 0,
            day_lower: 0,
            day_upper_bit: false,
            halt: false,
            carry: false,
        }
    }

    /// Read the RTC DH register (Day Upper + flags)
    /// Bit 0: Most significant bit (Bit 8) of Day Counter
    /// Bit 6: Halt (0=Active, 1=Stop Timer)
    /// Bit 7: Day Counter Carry Bit (1=Counter Overflow)
    pub fn read_day_upper(&self) -> u8 {
        let mut value = 0u8;
        if self.day_upper_bit {
            value |= 0b0000_0001;
        }
        if self.halt {
            value |= 0b0100_0000;
        }
        if self.carry {
            value |= 0b1000_0000;
        }
        value
    }

    /// Write to the RTC DH register (Day Upper + flags)
    pub fn write_day_upper(&mut self, value: u8) {
        self.day_upper_bit = (value & 0b0000_0001) != 0;
        self.halt = (value & 0b0100_0000) != 0;
        self.carry = (value & 0b1000_0000) != 0;
    }

    /// Calculate total elapsed seconds from the start_timestamp
    /// This derives the elapsed time directly from the timestamp, not from register fields
    pub fn get_elapsed_seconds(&self) -> u64 {
        if let Ok(elapsed) = platform_time::now().duration_since(self.start_timestamp) {
            elapsed.as_secs()
        } else {
            0
        }
    }

    /// Calculate total elapsed seconds from the current register values
    /// Used for converting register values back to a timestamp
    pub fn get_elapsed_seconds_from_registers(&self) -> u64 {
        let days = self.day_lower as u64 | ((self.day_upper_bit as u64) << 8);
        let hours = self.hours as u64;
        let minutes = self.minutes as u64;
        let seconds = self.seconds as u64;
        
        // Convert to total seconds
        days * 86400 + hours * 3600 + minutes * 60 + seconds
    }

    /// Sync register fields from the current timestamp
    /// Call this before modifying a register to ensure other registers have current values
    pub fn sync_registers_from_timestamp(&mut self) {
        let total_seconds = self.get_elapsed_seconds();
        
        // Calculate time components
        self.seconds = (total_seconds % 60) as u8;
        let total_minutes = total_seconds / 60;
        self.minutes = (total_minutes % 60) as u8;
        let total_hours = total_minutes / 60;
        self.hours = (total_hours % 24) as u8;
        let total_days = total_hours / 24;
        
        // Handle day counter (9-bit value: 0-511)
        if total_days <= 511 {
            self.day_lower = (total_days & 0xFF) as u8;
            self.day_upper_bit = (total_days & 0x100) != 0;
            // Don't modify carry here - it's only set on overflow detection
        } else {
            // Overflow occurred - set carry bit and wrap days
            let wrapped_days = total_days % 512;
            self.day_lower = (wrapped_days & 0xFF) as u8;
            self.day_upper_bit = (wrapped_days & 0x100) != 0;
            self.carry = true;
        }
    }

    /// Update the start_timestamp based on current register values
    /// This allows writing to RTC registers and maintaining timestamp accuracy
    /// New timestamp = current time - elapsed seconds (from registers)
    pub fn update_timestamp_from_registers(&mut self) {
        self.set_timestamp_from_elapsed_seconds(self.get_elapsed_seconds_from_registers());
    }

    /// Set the start_timestamp from a given number of elapsed seconds
    /// New timestamp = current time - elapsed_seconds
    pub fn set_timestamp_from_elapsed_seconds(&mut self, elapsed_seconds: u64) {
        use std::time::Duration;
        
        let elapsed = Duration::from_secs(elapsed_seconds);
        self.start_timestamp = platform_time::now() - elapsed;
    }

    /// Calculate updated elapsed seconds after writing a new value to a specific RTC register
    /// Takes current elapsed seconds, the register being written to, and the new value
    /// Returns the updated elapsed seconds with the specified component replaced
    pub fn calculate_elapsed_after_register_write(
        elapsed_seconds: u64,
        register: RTCRegister,
        new_value: u8,
    ) -> u64 {
        // Decompose current elapsed time into components
        let current_seconds = (elapsed_seconds % 60) as u8;
        let total_minutes = elapsed_seconds / 60;
        let current_minutes = (total_minutes % 60) as u8;
        let total_hours = total_minutes / 60;
        let current_hours = (total_hours % 24) as u8;
        let total_days = total_hours / 24;
        let current_day_lower = (total_days & 0xFF) as u8;
        let current_day_upper_bit = (total_days & 0x100) != 0;

        // Replace the appropriate component with the new value
        let (seconds, minutes, hours, day_lower, day_upper_bit) = match register {
            RTCRegister::Seconds => (new_value, current_minutes, current_hours, current_day_lower, current_day_upper_bit),
            RTCRegister::Minutes => (current_seconds, new_value, current_hours, current_day_lower, current_day_upper_bit),
            RTCRegister::Hours => (current_seconds, current_minutes, new_value, current_day_lower, current_day_upper_bit),
            RTCRegister::DayLower => (current_seconds, current_minutes, current_hours, new_value, current_day_upper_bit),
            RTCRegister::DayUpper => {
                // Only bit 0 affects elapsed time (day counter bit 8)
                let new_day_upper_bit = (new_value & 0x01) != 0;
                (current_seconds, current_minutes, current_hours, current_day_lower, new_day_upper_bit)
            }
        };

        // Recompose into elapsed seconds
        let days = day_lower as u64 | ((day_upper_bit as u64) << 8);
        days * 86400 + hours as u64 * 3600 + minutes as u64 * 60 + seconds as u64
    }
}

pub struct MBC3 {
    rom_bank_select: u8,
    rom_banks: Box<[Box<[u8; 0x4000]>; 0x80]>,
    ram_bank_select: u8,
    ram_banks: Box<[[u8; 0x2000]; 0x08]>,
    rtc_register_select: Option<RTCRegister>,
    ram_rtc_enabled: bool,
    rtc: RTCRegisters,
    /// Flag indicating whether RTC values have been latched
    rtc_latched: bool,
}

impl MBC3 {
    pub fn new(rom_banks: Box<[Box<[u8; 0x4000]>; 0x80]>) -> MBC3 {
        MBC3 {
            rom_bank_select: 1,
            rom_banks,
            ram_bank_select: 0,
            ram_banks: Box::new([[0u8; 0x2000]; 0x08]),
            rtc_register_select: None,
            ram_rtc_enabled: false,
            rtc: RTCRegisters::new(),
            rtc_latched: false,
        }
    }

    /// Calculate current RTC register value on-the-fly from timestamp
    fn get_current_rtc_value(&self, register: RTCRegister) -> u8 {
        if let Ok(elapsed) = platform_time::now().duration_since(self.rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            
            match register {
                RTCRegister::Seconds => (total_seconds % 60) as u8,
                RTCRegister::Minutes => ((total_seconds / 60) % 60) as u8,
                RTCRegister::Hours => ((total_seconds / 3600) % 24) as u8,
                RTCRegister::DayLower => {
                    let total_days = total_seconds / 86400;
                    (total_days & 0xFF) as u8
                }
                RTCRegister::DayUpper => {
                    let total_days = total_seconds / 86400;
                    let mut value = 0u8;
                    
                    // Bit 0: Day counter bit 8
                    if (total_days & 0x100) != 0 {
                        value |= 0b0000_0001;
                    }
                    
                    // Bit 6: Halt flag (from stored state)
                    if self.rtc.halt {
                        value |= 0b0100_0000;
                    }
                    
                    // Bit 7: Carry flag (set if days > 511)
                    if total_days > 511 {
                        value |= 0b1000_0000;
                    }
                    
                    value
                }
            }
        } else {
            0xFF // Error reading timestamp
        }
    }

    /// Latch the current RTC time by calculating elapsed time since start_timestamp
    /// and updating the RTC register fields
    fn latch_rtc(&mut self) {
        // TODO: Persist start_timestamp to disk for save games
        
        self.rtc_latched = true;
        
        if let Ok(elapsed) = platform_time::now().duration_since(self.rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            
            // Calculate time components
            let seconds = (total_seconds % 60) as u8;
            let total_minutes = total_seconds / 60;
            let minutes = (total_minutes % 60) as u8;
            let total_hours = total_minutes / 60;
            let hours = (total_hours % 24) as u8;
            let total_days = total_hours / 24;
            
            // Store in RTC registers
            self.rtc.seconds = seconds;
            self.rtc.minutes = minutes;
            self.rtc.hours = hours;
            
            // Handle day counter (9-bit value: 0-511)
            if total_days <= 511 {
                self.rtc.day_lower = (total_days & 0xFF) as u8;
                self.rtc.day_upper_bit = (total_days & 0x100) != 0;
                self.rtc.carry = false;
            } else {
                // Overflow occurred - set carry bit and wrap days
                let wrapped_days = total_days % 512;
                self.rtc.day_lower = (wrapped_days & 0xFF) as u8;
                self.rtc.day_upper_bit = (wrapped_days & 0x100) != 0;
                self.rtc.carry = true;
            }
        }
    }
}

impl ReadableMemory for MBC3 {
    fn read(&self, address: usize) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom_banks[0][address],
            0x4000..=0x7FFF => {
                let bank_select = self.rom_bank_select as usize;
                let physical_address = address & 0x3FFF;
                return self.rom_banks[bank_select][physical_address];
            }
            0xA000..=0xBFFF => {
                match self.rtc_register_select {
                    Some(rtc_reg) => {
                        // Return latched value if available, otherwise calculate on-the-fly
                        if self.rtc_latched {
                            match rtc_reg {
                                RTCRegister::Seconds => self.rtc.seconds,
                                RTCRegister::Minutes => self.rtc.minutes,
                                RTCRegister::Hours => self.rtc.hours,
                                RTCRegister::DayLower => self.rtc.day_lower,
                                RTCRegister::DayUpper => self.rtc.read_day_upper(),
                            }
                        } else {
                            self.get_current_rtc_value(rtc_reg)
                        }
                    }
                    None => {
                        // Read from RAM bank
                        let ram_bank_select = self.ram_bank_select as usize;
                        let physical_address = address & 0x1FFF;
                        self.ram_banks[ram_bank_select][physical_address]
                    }
                }
            }
            _ => {
                panic!("invalid address to read in MBC3, this must be a programming error");
            }
        }
    }
}

impl WritableMemory for MBC3 {
    fn write(&mut self, address: usize, value: u8) {
        match address {
            0x0000..=0x1FFF => {
                // RAM and RTC Enable/Disable
                // Writing 0x0A enables, writing 0x00 disables
                self.ram_rtc_enabled = (value & 0x0F) == 0x0A;
            }
            0x2000..=0x3FFF => {
                let mut rom_bank = value & 0x7F;
                if rom_bank == 0 {
                    rom_bank = 1
                }
                self.rom_bank_select = rom_bank;
            }
            0x4000..=0x5FFF => {
                match value {
                    0x00..=0x07 => {
                        self.ram_bank_select = value;
                        self.rtc_register_select = None;
                    }
                    0x08..=0x0C => {
                        self.rtc_register_select = RTCRegister::from_value(value);
                    }
                    _ => {
                        // not used, placeholder
                    }
                }
            }
            0x6000..=0x7FFF => {
                // Latch Clock Data
                // Writing 0x01 latches current RTC values
                if value == 0x01 {
                    self.latch_rtc();
                }
            }
            0xA000..=0xBFFF => {
                // Only allow writes if RAM/RTC is enabled
                if self.ram_rtc_enabled {
                    match self.rtc_register_select {
                        Some(rtc_reg) => {
                            // Get current elapsed seconds from timestamp
                            let current_elapsed = self.rtc.get_elapsed_seconds();
                            
                            // Calculate new elapsed seconds with the register value updated
                            let new_elapsed = RTCRegisters::calculate_elapsed_after_register_write(
                                current_elapsed,
                                rtc_reg,
                                value,
                            );
                            
                            // Write back to timestamp
                            self.rtc.set_timestamp_from_elapsed_seconds(new_elapsed);
                            
                            // For DayUpper, also update the halt and carry flags
                            if rtc_reg == RTCRegister::DayUpper {
                                self.rtc.halt = (value & 0b0100_0000) != 0;
                                self.rtc.carry = (value & 0b1000_0000) != 0;
                            }
                        }
                        None => {
                            // Write to RAM bank
                            let ram_bank_select = self.ram_bank_select as usize;
                            let physical_address = address & 0x1FFF;
                            self.ram_banks[ram_bank_select][physical_address] = value;
                        }
                    }
                }
            }
            _ => {
                // if this happens it must be a code error because the MMU should do something else
                panic!("invalid address to write to MBC3");
            }
        }
    }
}

impl MBC for MBC3 {
    fn from_rom(rom_data: &[u8]) -> Self {
        // Initialize ROM banks from the provided data
        // MBC3 supports up to 128 ROM banks (2MB)
        let mut rom_banks: Box<[Box<[u8; 0x4000]>; 0x80]> = Box::new(
            std::array::from_fn(|_| Box::new([0u8; 0x4000]))
        );

        // Copy ROM data into banks (each bank is 16KB = 0x4000 bytes)
        for (i, chunk) in rom_data.chunks(0x4000).enumerate() {
            if i >= 0x80 {
                break; // Max 128 banks
            }
            rom_banks[i][..chunk.len()].copy_from_slice(chunk);
        }

        MBC3 {
            rom_bank_select: 1,
            rom_banks,
            ram_bank_select: 0,
            ram_banks: Box::new([[0u8; 0x2000]; 0x08]),
            rtc_register_select: None,
            ram_rtc_enabled: false,
            rtc: RTCRegisters::new(),
            rtc_latched: false,
        }
    }

    fn write_rom(&mut self, address: usize, value: u8) {
        match address {
            0x0000..=0x3FFF => {
                // Bank 0 (fixed)
                self.rom_banks[0][address] = value;
            }
            0x4000..=0x7FFF => {
                // Switchable bank
                let bank = self.rom_bank_select as usize;
                let offset = address & 0x3FFF;
                self.rom_banks[bank][offset] = value;
            }
            _ => {} // Ignore writes outside ROM range
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_mbc3() -> MBC3 {
        let rom_banks = Box::new([(); 0x80].map(|_| Box::new([0u8; 0x4000])));
        MBC3::new(rom_banks)
    }

    #[test]
    fn test_mbc3_initializes_with_bank_1() {
        let mbc3 = setup_mbc3();
        assert_eq!(mbc3.rom_bank_select, 1);
        assert_eq!(mbc3.ram_bank_select, 0);
    }

    #[test]
    fn test_mbc3_ram_bank_select_up_to_7() {
        let mut mbc3 = setup_mbc3();
        
        // Test selecting each RAM bank 0-7
        for bank in 0..=7u8 {
            mbc3.write(0x4000, bank);
            assert_eq!(mbc3.ram_bank_select, bank);
        }
    }

    #[test]
    fn test_mbc3_rom_bank_0_maps_to_1() {
        let mut mbc3 = setup_mbc3();
        
        // Writing 0 to ROM bank select should map to bank 1
        mbc3.write(0x2000, 0x00);
        assert_eq!(mbc3.rom_bank_select, 1);
    }

    #[test]
    fn test_mbc3_rom_bank_select_masks_to_7_bits() {
        let mut mbc3 = setup_mbc3();
        
        // Writing 0xFF should mask to 0x7F (127)
        mbc3.write(0x2000, 0xFF);
        assert_eq!(mbc3.rom_bank_select, 0x7F);
    }

    #[test]
    fn test_mbc3_rtc_register_selection() {
        let mut mbc3 = setup_mbc3();
        
        // Test selecting RTC Seconds (0x08)
        mbc3.write(0x4000, 0x08);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::Seconds));
        
        // Test selecting RTC Minutes (0x09)
        mbc3.write(0x4000, 0x09);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::Minutes));
        
        // Test selecting RTC Hours (0x0A)
        mbc3.write(0x4000, 0x0A);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::Hours));
        
        // Test selecting RTC Day Lower (0x0B)
        mbc3.write(0x4000, 0x0B);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::DayLower));
        
        // Test selecting RTC Day Upper (0x0C)
        mbc3.write(0x4000, 0x0C);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::DayUpper));
    }

    #[test]
    fn test_mbc3_ram_bank_select_clears_rtc_register() {
        let mut mbc3 = setup_mbc3();
        
        // Select an RTC register first
        mbc3.write(0x4000, 0x08);
        assert_eq!(mbc3.rtc_register_select, Some(RTCRegister::Seconds));
        
        // Selecting a RAM bank should clear RTC register selection
        mbc3.write(0x4000, 0x03);
        assert_eq!(mbc3.ram_bank_select, 3);
        assert_eq!(mbc3.rtc_register_select, None);
    }

    #[test]
    fn test_mbc3_ram_disabled_by_default() {
        let mut mbc3 = setup_mbc3();
        
        // RAM should be disabled by default
        assert!(!mbc3.ram_rtc_enabled);
        
        // Try to write to RAM - should be ignored
        mbc3.write(0xA000, 0x42);
        assert_eq!(mbc3.read(0xA000), 0x00);
    }

    #[test]
    fn test_mbc3_ram_enable_with_0x0a() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM by writing 0x0A
        mbc3.write(0x0000, 0x0A);
        assert!(mbc3.ram_rtc_enabled);
        
        // Now writes should work
        mbc3.write(0xA000, 0x42);
        assert_eq!(mbc3.read(0xA000), 0x42);
    }

    #[test]
    fn test_mbc3_ram_disable_with_0x00() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM first
        mbc3.write(0x0000, 0x0A);
        mbc3.write(0xA000, 0x42);
        assert_eq!(mbc3.read(0xA000), 0x42);
        
        // Disable RAM by writing 0x00
        mbc3.write(0x0000, 0x00);
        assert!(!mbc3.ram_rtc_enabled);
        
        // Attempt to write should be ignored
        mbc3.write(0xA000, 0xFF);
        assert_eq!(mbc3.read(0xA000), 0x42); // Still has old value
    }

    #[test]
    fn test_mbc3_ram_enable_lower_4_bits() {
        let mut mbc3 = setup_mbc3();
        
        // Only lower 4 bits should matter - 0x1A should enable (lower 4 bits = 0x0A)
        mbc3.write(0x0000, 0x1A);
        assert!(mbc3.ram_rtc_enabled);
        
        // 0x2A should also enable
        mbc3.write(0x0000, 0x00);
        mbc3.write(0x0000, 0x2A);
        assert!(mbc3.ram_rtc_enabled);
        
        // 0x0B should disable (lower 4 bits = 0x0B)
        mbc3.write(0x0000, 0x0B);
        assert!(!mbc3.ram_rtc_enabled);
    }

    #[test]
    fn test_mbc3_rom_bank_reading() {
        let mut rom_banks = Box::new([(); 0x80].map(|_| Box::new([0u8; 0x4000])));
        
        // Set unique values in bank 0 and bank 5
        rom_banks[0][0x100] = 0xAA;
        rom_banks[5][0x200] = 0xBB;
        
        let mut mbc3 = MBC3::new(rom_banks);
        
        // Read from bank 0 (0x0000-0x3FFF)
        assert_eq!(mbc3.read(0x0100), 0xAA);
        
        // Select bank 5 and read from it (0x4000-0x7FFF)
        mbc3.write(0x2000, 0x05);
        assert_eq!(mbc3.read(0x4200), 0xBB);
    }

    #[test]
    fn test_mbc3_ram_bank_reading_and_writing() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM
        mbc3.write(0x0000, 0x0A);
        
        // Write to RAM bank 0
        mbc3.write(0xA000, 0x11);
        mbc3.write(0xA100, 0x22);
        
        // Switch to RAM bank 3
        mbc3.write(0x4000, 0x03);
        mbc3.write(0xA000, 0x33);
        mbc3.write(0xA100, 0x44);
        
        // Switch back to bank 0 and verify
        mbc3.write(0x4000, 0x00);
        assert_eq!(mbc3.read(0xA000), 0x11);
        assert_eq!(mbc3.read(0xA100), 0x22);
        
        // Switch to bank 3 and verify
        mbc3.write(0x4000, 0x03);
        assert_eq!(mbc3.read(0xA000), 0x33);
        assert_eq!(mbc3.read(0xA100), 0x44);
    }

    #[test]
    fn test_mbc3_rtc_latch_flag_starts_false() {
        let mbc3 = setup_mbc3();
        assert!(!mbc3.rtc_latched);
    }

    #[test]
    fn test_mbc3_rtc_latch_on_write_0x01() {
        let mut mbc3 = setup_mbc3();
        
        // Writing 0x01 to 0x6000-0x7FFF should set latch flag
        mbc3.write(0x6000, 0x01);
        assert!(mbc3.rtc_latched);
        
        // Writing other values should not change the flag
        let mut mbc3 = setup_mbc3();
        mbc3.write(0x6000, 0x00);
        assert!(!mbc3.rtc_latched);
        
        mbc3.write(0x6000, 0xFF);
        assert!(!mbc3.rtc_latched);
    }

    #[test]
    fn test_mbc3_rtc_reading_without_latch() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM/RTC
        mbc3.write(0x0000, 0x0A);
        
        // Select RTC Seconds register
        mbc3.write(0x4000, 0x08);
        
        // Read should return dynamically calculated value (not latched)
        let seconds1 = mbc3.read(0xA000);
        
        // Sleep a bit and read again - value should potentially be different
        // (This is hard to test deterministically, but we can at least verify it doesn't panic)
        let seconds2 = mbc3.read(0xA000);
        
        // Both should be valid seconds (0-59)
        assert!(seconds1 <= 59);
        assert!(seconds2 <= 59);
    }

    #[test]
    fn test_mbc3_rtc_reading_with_latch() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM/RTC
        mbc3.write(0x0000, 0x0A);
        
        // Select RTC Seconds register
        mbc3.write(0x4000, 0x08);
        
        // Latch the RTC
        mbc3.write(0x6000, 0x01);
        
        // Read latched value
        let seconds1 = mbc3.read(0xA000);
        let seconds2 = mbc3.read(0xA000);
        
        // Values should be identical (frozen)
        assert_eq!(seconds1, seconds2);
        assert!(seconds1 <= 59);
    }

    #[test]
    fn test_mbc3_rtc_all_registers_latched() {
        let mut mbc3 = setup_mbc3();
        
        // Enable RAM/RTC
        mbc3.write(0x0000, 0x0A);
        
        // Latch the RTC
        mbc3.write(0x6000, 0x01);
        
        // Read all RTC registers
        mbc3.write(0x4000, 0x08); // Seconds
        let seconds = mbc3.read(0xA000);
        
        mbc3.write(0x4000, 0x09); // Minutes
        let minutes = mbc3.read(0xA000);
        
        mbc3.write(0x4000, 0x0A); // Hours
        let hours = mbc3.read(0xA000);
        
        mbc3.write(0x4000, 0x0B); // Day Lower
        let day_lower = mbc3.read(0xA000);
        
        mbc3.write(0x4000, 0x0C); // Day Upper
        let day_upper = mbc3.read(0xA000);
        
        // Verify all values are in valid ranges
        assert!(seconds <= 59);
        assert!(minutes <= 59);
        assert!(hours <= 23);
        // day_lower can be 0-255
        // day_upper has bits 0, 6, 7 used
        assert_eq!(day_upper & 0b00111110, 0); // Bits 1-5 should be 0
    }

    #[test]
    fn test_mbc3_rtc_write_protection() {
        let mut mbc3 = setup_mbc3();
        
        // RTC is disabled by default
        mbc3.write(0x4000, 0x08); // Select RTC Seconds
        mbc3.write(0xA000, 0x42); // Try to write - should be ignored
        
        // Enable RTC
        mbc3.write(0x0000, 0x0A);
        
        // TODO: Implement RTC register writing
        // This test documents expected behavior even though writing is not yet implemented
        mbc3.write(0xA000, 0x42);
        // When implemented, this should update the RTC register
    }

    #[test]
    fn test_mbc3_rtc_day_upper_register_bit_packing() {
        let mut rtc = RTCRegisters::new();
        
        // Test setting individual bits
        rtc.day_upper_bit = true;
        rtc.halt = false;
        rtc.carry = false;
        assert_eq!(rtc.read_day_upper(), 0b0000_0001);
        
        rtc.day_upper_bit = false;
        rtc.halt = true;
        rtc.carry = false;
        assert_eq!(rtc.read_day_upper(), 0b0100_0000);
        
        rtc.day_upper_bit = false;
        rtc.halt = false;
        rtc.carry = true;
        assert_eq!(rtc.read_day_upper(), 0b1000_0000);
        
        // Test all bits set
        rtc.day_upper_bit = true;
        rtc.halt = true;
        rtc.carry = true;
        assert_eq!(rtc.read_day_upper(), 0b1100_0001);
    }

    #[test]
    fn test_mbc3_rtc_day_upper_register_bit_unpacking() {
        let mut rtc = RTCRegisters::new();
        
        // Test unpacking individual bits
        rtc.write_day_upper(0b0000_0001);
        assert!(rtc.day_upper_bit);
        assert!(!rtc.halt);
        assert!(!rtc.carry);
        
        rtc.write_day_upper(0b0100_0000);
        assert!(!rtc.day_upper_bit);
        assert!(rtc.halt);
        assert!(!rtc.carry);
        
        rtc.write_day_upper(0b1000_0000);
        assert!(!rtc.day_upper_bit);
        assert!(!rtc.halt);
        assert!(rtc.carry);
        
        // Test all bits set
        rtc.write_day_upper(0b1100_0001);
        assert!(rtc.day_upper_bit);
        assert!(rtc.halt);
        assert!(rtc.carry);
        
        // Test that other bits are ignored
        rtc.write_day_upper(0b0011_1110);
        assert!(!rtc.day_upper_bit);
        assert!(!rtc.halt);
        assert!(!rtc.carry);
    }

    #[test]
    fn test_mbc3_rtc_latch_updates_all_registers() {
        let mut mbc3 = setup_mbc3();
        
        // Latch the RTC
        mbc3.write(0x6000, 0x01);
        
        // Verify that latching set the rtc_latched flag
        assert!(mbc3.rtc_latched);
        
        // The latched values should be based on elapsed time from start_timestamp
        // Since we just created the MBC3, elapsed time should be minimal
        assert!(mbc3.rtc.seconds <= 59);
        assert!(mbc3.rtc.minutes <= 59);
        assert!(mbc3.rtc.hours <= 23);
    }

    #[test]
    fn test_mbc3_rtc_carry_flag_on_overflow() {
        let mut mbc3 = setup_mbc3();
        
        // Manually set the timestamp to simulate 512+ days elapsed
        // (We can't actually wait that long, but we can verify the logic is there)
        
        // For now, just verify the carry flag is initialized to false
        assert!(!mbc3.rtc.carry);
        
        // TODO: Test actual overflow behavior when we have a way to manipulate timestamps
        // The latch_rtc() method should set carry=true when days > 511
    }

    #[test]
    fn test_mbc3_invalid_rtc_register_select() {
        let mut mbc3 = setup_mbc3();
        
        // Writing invalid RTC register values (0x0D-0xFF) should not select an RTC register
        mbc3.write(0x4000, 0x0D);
        assert_eq!(mbc3.rtc_register_select, None);
        
        mbc3.write(0x4000, 0xFF);
        assert_eq!(mbc3.rtc_register_select, None);
    }

    #[test]
    fn test_mbc3_rtc_register_enum_from_value() {
        assert_eq!(RTCRegister::from_value(0x08), Some(RTCRegister::Seconds));
        assert_eq!(RTCRegister::from_value(0x09), Some(RTCRegister::Minutes));
        assert_eq!(RTCRegister::from_value(0x0A), Some(RTCRegister::Hours));
        assert_eq!(RTCRegister::from_value(0x0B), Some(RTCRegister::DayLower));
        assert_eq!(RTCRegister::from_value(0x0C), Some(RTCRegister::DayUpper));
        
        // Invalid values
        assert_eq!(RTCRegister::from_value(0x00), None);
        assert_eq!(RTCRegister::from_value(0x07), None);
        assert_eq!(RTCRegister::from_value(0x0D), None);
        assert_eq!(RTCRegister::from_value(0xFF), None);
    }

    #[test]
    fn test_rtc_registers_get_elapsed_seconds_simple() {
        let mut rtc = RTCRegisters::new();
        
        // Test simple seconds only
        rtc.seconds = 42;
        rtc.minutes = 0;
        rtc.hours = 0;
        rtc.day_lower = 0;
        rtc.day_upper_bit = false;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 42);
    }

    #[test]
    fn test_rtc_registers_get_elapsed_seconds_with_minutes() {
        let mut rtc = RTCRegisters::new();
        
        // Test 5 minutes and 30 seconds = 330 seconds
        rtc.seconds = 30;
        rtc.minutes = 5;
        rtc.hours = 0;
        rtc.day_lower = 0;
        rtc.day_upper_bit = false;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 5 * 60 + 30);
    }

    #[test]
    fn test_rtc_registers_get_elapsed_seconds_with_hours() {
        let mut rtc = RTCRegisters::new();
        
        // Test 2 hours, 15 minutes, 45 seconds = 8145 seconds
        rtc.seconds = 45;
        rtc.minutes = 15;
        rtc.hours = 2;
        rtc.day_lower = 0;
        rtc.day_upper_bit = false;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 2 * 3600 + 15 * 60 + 45);
    }

    #[test]
    fn test_rtc_registers_get_elapsed_seconds_with_days() {
        let mut rtc = RTCRegisters::new();
        
        // Test 3 days, 12 hours, 30 minutes, 15 seconds
        rtc.seconds = 15;
        rtc.minutes = 30;
        rtc.hours = 12;
        rtc.day_lower = 3;
        rtc.day_upper_bit = false;
        let expected = 3 * 86400 + 12 * 3600 + 30 * 60 + 15;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), expected);
    }

    #[test]
    fn test_rtc_registers_get_elapsed_seconds_with_day_upper_bit() {
        let mut rtc = RTCRegisters::new();
        
        // Test day counter with upper bit set (256+ days)
        // 256 days = day_lower=0, day_upper_bit=true
        rtc.seconds = 0;
        rtc.minutes = 0;
        rtc.hours = 0;
        rtc.day_lower = 0;
        rtc.day_upper_bit = true;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 256 * 86400);
        
        // Test 257 days = day_lower=1, day_upper_bit=true
        rtc.day_lower = 1;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 257 * 86400);
        
        // Test 511 days (max before overflow) = day_lower=255, day_upper_bit=true
        rtc.day_lower = 255;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), 511 * 86400);
    }

    #[test]
    fn test_rtc_timestamp_to_registers_and_back() {
        use std::time::Duration;
        
        let test_cases = vec![
            42u64,                      // 42 seconds
            3661,                       // 1 hour, 1 minute, 1 second
            86400,                      // 1 day
            86400 * 7 + 3600 * 5 + 60 * 30 + 45,  // 7 days, 5 hours, 30 min, 45 sec
            86400 * 100,                // 100 days
            86400 * 256,                // 256 days (tests day_upper_bit)
            86400 * 365,                // 365 days
        ];
        
        for total_seconds in test_cases {
            let mut mbc3 = setup_mbc3();
            
            // Manually set the start timestamp to a fixed point in the past
            let elapsed = Duration::from_secs(total_seconds);
            mbc3.rtc.start_timestamp = platform_time::now() - elapsed;
            
            // Latch the RTC (this converts timestamp to register values)
            mbc3.write(0x6000, 0x01);
            
            // Convert register values back to elapsed seconds
            let recovered_seconds = mbc3.rtc.get_elapsed_seconds_from_registers();
            
            // They should match (within rounding)
            assert_eq!(recovered_seconds, total_seconds, 
                "Round-trip conversion failed for {} seconds", total_seconds);
        }
    }

    #[test]
    fn test_rtc_registers_to_timestamp_precision() {
        let mut rtc = RTCRegisters::new();
        
        // Test maximum valid values before overflow
        rtc.seconds = 59;
        rtc.minutes = 59;
        rtc.hours = 23;
        rtc.day_lower = 255;
        rtc.day_upper_bit = true;  // Day 511
        
        let expected = 511 * 86400 + 23 * 3600 + 59 * 60 + 59;
        assert_eq!(rtc.get_elapsed_seconds_from_registers(), expected);
    }

    #[test]
    fn test_rtc_dynamic_reading_matches_conversion() {
        use std::time::Duration;
        
        let mut mbc3 = setup_mbc3();
        
        // Set timestamp to a known elapsed time (e.g., 10 days, 5 hours, 30 minutes, 45 seconds)
        let elapsed_seconds = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        let elapsed = Duration::from_secs(elapsed_seconds);
        mbc3.rtc.start_timestamp = platform_time::now() - elapsed;
        
        // Enable RTC
        mbc3.write(0x0000, 0x0A);
        
        // Read dynamic values (without latching)
        mbc3.write(0x4000, 0x08); // Seconds
        let seconds = mbc3.read(0xA000);
        assert_eq!(seconds, 45);
        
        mbc3.write(0x4000, 0x09); // Minutes
        let minutes = mbc3.read(0xA000);
        assert_eq!(minutes, 30);
        
        mbc3.write(0x4000, 0x0A); // Hours
        let hours = mbc3.read(0xA000);
        assert_eq!(hours, 5);
        
        mbc3.write(0x4000, 0x0B); // Day Lower
        let day_lower = mbc3.read(0xA000);
        assert_eq!(day_lower, 10);
        
        mbc3.write(0x4000, 0x0C); // Day Upper
        let day_upper = mbc3.read(0xA000);
        assert_eq!(day_upper & 0x01, 0); // Day upper bit should be 0 for day 10
    }

    #[test]
    fn test_rtc_latched_reading_matches_conversion() {
        use std::time::Duration;
        
        let mut mbc3 = setup_mbc3();
        
        // Set timestamp to a known elapsed time
        let elapsed_seconds = 50 * 86400 + 12 * 3600 + 45 * 60 + 30; // 50 days, 12h, 45m, 30s
        let elapsed = Duration::from_secs(elapsed_seconds);
        mbc3.rtc.start_timestamp = platform_time::now() - elapsed;
        
        // Enable RTC and latch
        mbc3.write(0x0000, 0x0A);
        mbc3.write(0x6000, 0x01);
        
        // Verify latched values
        assert_eq!(mbc3.rtc.seconds, 30);
        assert_eq!(mbc3.rtc.minutes, 45);
        assert_eq!(mbc3.rtc.hours, 12);
        assert_eq!(mbc3.rtc.day_lower, 50);
        assert_eq!(mbc3.rtc.day_upper_bit, false);
        
        // Convert back and verify
        let recovered = mbc3.rtc.get_elapsed_seconds_from_registers();
        assert_eq!(recovered, elapsed_seconds);
    }

    #[test]
    fn test_rtc_get_elapsed_seconds_from_timestamp() {
        use std::time::Duration;
        
        let mut rtc = RTCRegisters::new();
        
        // Set timestamp to a known elapsed time
        let expected_seconds = 12345u64;
        rtc.start_timestamp = platform_time::now() - Duration::from_secs(expected_seconds);
        
        // get_elapsed_seconds should derive from timestamp
        let elapsed = rtc.get_elapsed_seconds();
        
        // Should match within 1 second
        assert!((elapsed as i64 - expected_seconds as i64).abs() <= 1);
    }

    #[test]
    fn test_rtc_sync_registers_from_timestamp() {
        use std::time::Duration;
        
        let mut rtc = RTCRegisters::new();
        
        // Set timestamp to 10 days, 5 hours, 30 minutes, 45 seconds
        let elapsed_seconds = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        rtc.start_timestamp = platform_time::now() - Duration::from_secs(elapsed_seconds);
        
        // Sync registers from timestamp
        rtc.sync_registers_from_timestamp();
        
        // Verify registers are correct
        assert_eq!(rtc.seconds, 45);
        assert_eq!(rtc.minutes, 30);
        assert_eq!(rtc.hours, 5);
        assert_eq!(rtc.day_lower, 10);
        assert_eq!(rtc.day_upper_bit, false);
    }

    #[test]
    fn test_rtc_write_register_workflow() {
        use std::time::Duration;
        
        let mut rtc = RTCRegisters::new();
        
        // Start with 10 days, 5 hours, 30 minutes, 45 seconds elapsed
        let initial_seconds = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        rtc.start_timestamp = platform_time::now() - Duration::from_secs(initial_seconds);
        
        // Workflow for writing to a register:
        // 1. Sync registers from timestamp (get current values)
        rtc.sync_registers_from_timestamp();
        
        // 2. Modify the desired register (e.g., set seconds to 0)
        rtc.seconds = 0;
        
        // 3. Update timestamp from registers
        rtc.update_timestamp_from_registers();
        
        // Now elapsed time should reflect the change (45 seconds less)
        let new_elapsed = rtc.get_elapsed_seconds();
        let expected = 10 * 86400 + 5 * 3600 + 30 * 60 + 0;
        
        assert!((new_elapsed as i64 - expected as i64).abs() <= 1);
    }

    #[test]
    fn test_rtc_update_timestamp_from_registers() {
        use std::time::Duration;
        
        let mut rtc = RTCRegisters::new();
        
        // Set register values to a specific time
        rtc.seconds = 45;
        rtc.minutes = 30;
        rtc.hours = 12;
        rtc.day_lower = 10;
        rtc.day_upper_bit = false;
        
        // Update timestamp from these register values
        rtc.update_timestamp_from_registers();
        
        // Now when we calculate elapsed time from the timestamp, it should match
        if let Ok(elapsed) = platform_time::now().duration_since(rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            let expected = 10 * 86400 + 12 * 3600 + 30 * 60 + 45;
            
            // Should match within 1 second (accounting for test execution time)
            assert!((total_seconds as i64 - expected as i64).abs() <= 1);
        } else {
            panic!("Failed to calculate duration");
        }
    }

    #[test]
    fn test_rtc_register_write_updates_timestamp() {
        let mut rtc = RTCRegisters::new();
        
        // Start with zeros
        rtc.seconds = 0;
        rtc.minutes = 0;
        rtc.hours = 0;
        rtc.day_lower = 0;
        rtc.day_upper_bit = false;
        rtc.update_timestamp_from_registers();
        
        // "Write" to seconds register
        rtc.seconds = 42;
        rtc.update_timestamp_from_registers();
        
        // Verify the timestamp now reflects 42 seconds elapsed
        if let Ok(elapsed) = platform_time::now().duration_since(rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            assert!((total_seconds as i64 - 42).abs() <= 1);
        } else {
            panic!("Failed to calculate duration");
        }
    }

    #[test]
    fn test_rtc_register_write_sequence() {
        let mut rtc = RTCRegisters::new();
        
        // Initialize to zero and set timestamp
        rtc.seconds = 0;
        rtc.minutes = 0;
        rtc.hours = 0;
        rtc.day_lower = 0;
        rtc.day_upper_bit = false;
        rtc.update_timestamp_from_registers();
        
        // Write sequence: set to 5 days, 3 hours, 15 minutes, 30 seconds
        rtc.seconds = 30;
        rtc.update_timestamp_from_registers();
        
        rtc.minutes = 15;
        rtc.update_timestamp_from_registers();
        
        rtc.hours = 3;
        rtc.update_timestamp_from_registers();
        
        rtc.day_lower = 5;
        rtc.update_timestamp_from_registers();
        
        // Verify final timestamp
        let expected = 5 * 86400 + 3 * 3600 + 15 * 60 + 30;
        if let Ok(elapsed) = platform_time::now().duration_since(rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            assert!((total_seconds as i64 - expected as i64).abs() <= 1);
        } else {
            panic!("Failed to calculate duration");
        }
    }

    #[test]
    fn test_rtc_update_timestamp_with_day_upper_bit() {
        use std::time::Duration;
        
        let mut rtc = RTCRegisters::new();
        
        // Set to 300 days (day_lower=44, day_upper_bit=true since 300 = 256 + 44)
        rtc.seconds = 0;
        rtc.minutes = 0;
        rtc.hours = 0;
        rtc.day_lower = 44;
        rtc.day_upper_bit = true;
        
        rtc.update_timestamp_from_registers();
        
        // Verify
        if let Ok(elapsed) = platform_time::now().duration_since(rtc.start_timestamp) {
            let total_seconds = elapsed.as_secs();
            let expected = 300 * 86400;
            assert!((total_seconds as i64 - expected as i64).abs() <= 1);
        } else {
            panic!("Failed to calculate duration");
        }
    }

    #[test]
    fn test_rtc_write_read_consistency() {
        use std::time::Duration;
        
        let mut mbc3 = setup_mbc3();
        
        // Set up initial RTC values
        mbc3.rtc.seconds = 15;
        mbc3.rtc.minutes = 30;
        mbc3.rtc.hours = 8;
        mbc3.rtc.day_lower = 25;
        mbc3.rtc.day_upper_bit = false;
        
        // Update timestamp to match these register values
        mbc3.rtc.update_timestamp_from_registers();
        
        // Enable RTC
        mbc3.write(0x0000, 0x0A);
        
        // Latch the values
        mbc3.write(0x6000, 0x01);
        
        // Read back the values - they should match what we set
        mbc3.write(0x4000, 0x08); // Select seconds
        assert_eq!(mbc3.read(0xA000), 15);
        
        mbc3.write(0x4000, 0x09); // Select minutes
        assert_eq!(mbc3.read(0xA000), 30);
        
        mbc3.write(0x4000, 0x0A); // Select hours
        assert_eq!(mbc3.read(0xA000), 8);
        
        mbc3.write(0x4000, 0x0B); // Select day lower
        assert_eq!(mbc3.read(0xA000), 25);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_seconds() {
        // 10 days, 5 hours, 30 minutes, 45 seconds
        let initial = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        
        // Write 0 to seconds register
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::Seconds,
            0,
        );
        
        let expected = 10 * 86400 + 5 * 3600 + 30 * 60 + 0;
        assert_eq!(updated, expected);
        
        // Write 59 to seconds register
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::Seconds,
            59,
        );
        
        let expected = 10 * 86400 + 5 * 3600 + 30 * 60 + 59;
        assert_eq!(updated, expected);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_minutes() {
        // 10 days, 5 hours, 30 minutes, 45 seconds
        let initial = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        
        // Write 15 to minutes register
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::Minutes,
            15,
        );
        
        let expected = 10 * 86400 + 5 * 3600 + 15 * 60 + 45;
        assert_eq!(updated, expected);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_hours() {
        // 10 days, 5 hours, 30 minutes, 45 seconds
        let initial = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        
        // Write 23 to hours register
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::Hours,
            23,
        );
        
        let expected = 10 * 86400 + 23 * 3600 + 30 * 60 + 45;
        assert_eq!(updated, expected);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_day_lower() {
        // 10 days, 5 hours, 30 minutes, 45 seconds
        let initial = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        
        // Write 100 to day_lower register
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::DayLower,
            100,
        );
        
        let expected = 100 * 86400 + 5 * 3600 + 30 * 60 + 45;
        assert_eq!(updated, expected);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_day_upper() {
        // 10 days, 5 hours, 30 minutes, 45 seconds
        let initial = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        
        // Write 0x01 to day_upper register (set day bit 8)
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::DayUpper,
            0x01,
        );
        
        // Days should now be 256 + 10 = 266
        let expected = 266 * 86400 + 5 * 3600 + 30 * 60 + 45;
        assert_eq!(updated, expected);
        
        // Write 0x00 to day_upper register (clear day bit 8)
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::DayUpper,
            0x00,
        );
        
        // Days should stay as 10 (lower bits only)
        let expected = 10 * 86400 + 5 * 3600 + 30 * 60 + 45;
        assert_eq!(updated, expected);
    }

    #[test]
    fn test_calculate_elapsed_after_register_write_day_upper_ignores_flags() {
        // 300 days (256 + 44), 0 hours, 0 minutes, 0 seconds
        let initial = 300 * 86400;
        
        // Write 0xC1 (all bits set: day_upper=1, halt=1, carry=1)
        // Only bit 0 should affect elapsed time
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::DayUpper,
            0xC1,
        );
        
        // Days should stay as 300 (44 + 256)
        assert_eq!(updated, 300 * 86400);
        
        // Write 0xC0 (halt=1, carry=1, but day_upper=0)
        let updated = RTCRegisters::calculate_elapsed_after_register_write(
            initial,
            RTCRegister::DayUpper,
            0xC0,
        );
        
        // Days should now be 44 (only lower bits)
        assert_eq!(updated, 44 * 86400);
    }

    #[test]
    fn test_calculate_elapsed_preserves_other_components() {
        // Start with a complex time: 300 days, 12 hours, 30 minutes, 45 seconds
        let initial = 300 * 86400 + 12 * 3600 + 30 * 60 + 45;
        
        // Write each register and verify only that component changes
        let after_seconds = RTCRegisters::calculate_elapsed_after_register_write(
            initial, RTCRegister::Seconds, 0);
        assert_eq!(after_seconds, 300 * 86400 + 12 * 3600 + 30 * 60 + 0);
        
        let after_minutes = RTCRegisters::calculate_elapsed_after_register_write(
            initial, RTCRegister::Minutes, 0);
        assert_eq!(after_minutes, 300 * 86400 + 12 * 3600 + 0 * 60 + 45);
        
        let after_hours = RTCRegisters::calculate_elapsed_after_register_write(
            initial, RTCRegister::Hours, 0);
        assert_eq!(after_hours, 300 * 86400 + 0 * 3600 + 30 * 60 + 45);
        
        let after_day_lower = RTCRegisters::calculate_elapsed_after_register_write(
            initial, RTCRegister::DayLower, 0);
        // 300 = 256 + 44, so clearing day_lower leaves 256
        assert_eq!(after_day_lower, 256 * 86400 + 12 * 3600 + 30 * 60 + 45);
    }
}
