mod hardware_registers;
mod interrupt_enable;
mod lcd;
mod palette;
mod timer;

pub use hardware_registers::HardwareRegisters;
pub use interrupt_enable::InterruptEnable;
pub use lcd::{LCDCRegister, LCDMode, STATRegister};
pub use palette::PaletteData;
pub use timer::TimerControl;

use crate::gpu::VRAM;
use crate::interrupts::Interrupts;
use crate::mbc::{MBC, MBC3};
use crate::sprite::Sprite;

pub struct MMU {
    pub vram: VRAM,
    mbc: Box<dyn MBC>,
    working_memory: Box<[u8; 0x2000]>,
    internal_memory: Box<[u8; 0x7F]>,
    oam: Box<[Sprite; 40]>,
    interrupts: Interrupts,
    registers: HardwareRegisters,
    timer_counter: u16,
    tima_counter: u32,
}

impl MMU {
    pub fn new(vram: VRAM, mbc: Box<dyn MBC>) -> MMU {
        let sprites: Box<[Sprite; 40]> = Box::new([(); 40].map(|_| Sprite::new()));

        MMU {
            vram,
            mbc,
            working_memory: Box::new([0u8; 0x2000]),
            internal_memory: Box::new([0u8; 0x7F]),
            oam: sprites,
            interrupts: Interrupts::new(),
            registers: HardwareRegisters::new(),
            timer_counter: 0,
            tima_counter: 0,
        }
    }

    pub fn new_with_mbc3() -> MMU {
        let rom_banks = Box::new([(); 0x80].map(|_| Box::new([0u8; 0x4000])));
        let mbc3 = MBC3::new(rom_banks);

        let mut mmu = MMU::new(VRAM::new(), Box::new(mbc3));
        // Enable RAM access for MBC3 (write 0x0A to 0x0000-0x1FFF range)
        mmu.write(0x0000, 0x0A);
        mmu
    }

    /// Write directly to ROM for testing purposes.
    /// This bypasses normal MBC write behavior.
    pub fn write_rom(&mut self, address: u16, value: u8) {
        self.mbc.write_rom(address as usize, value);
    }

    pub fn read(&self, address: u16) -> u8 {
        let address = address as usize;
        match address {
            0x0000..=0x7FFF => self.mbc.read(address),
            0x8000..=0x9FFF => self.vram.read(address),
            0xA000..=0xBFFF => self.mbc.read(address),
            0xC000..=0xDFFF => {
                let address = 0x1FFF & address;
                self.working_memory[address]
            }
            0xE000..=0xFDFF => {
                // forbidden according to manual but in actuality, it's a echo of working ram
                panic!("unimplemented read from 0xE000..=0xFDFF")
            }
            0xFE00..=0xFE9F => self.read_oam(address),
            0xFEA0..=0xFEFF => {
                // This memory range is not used by the Game Boy hardware.
                // Intentionally not implemented as its function is not defined.
                panic!("unimplemented");
            }
            0xFF00..=0xFF7F => self.read_register(address),
            0xFF80..=0xFFFE => self.internal_memory[address - 0xFF80],
            0xFFFF => self.registers.ie.to_byte(),
            _ => panic!("unimplemented address space"),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {
        let address = address as usize;
        match address {
            0x0000..=0x7FFF => self.mbc.write(address, value),
            0x8000..=0x9FFF => self.vram.write(address, value),
            0xA000..=0xBFFF => self.mbc.write(address, value),
            0xC000..=0xDFFF => {
                let address = address & 0x1FFF;
                self.working_memory[address] = value;
            }
            0xE000..=0xFDFF => {
                // forbidden according to manual but in actuality, it's a echo of working ram
                panic!("unimplemented write to 0xE000..=0xFDFF")
            }
            0xFE00..=0xFE9F => {
                self.write_oam(address, value);
            }
            0xFEA0..=0xFEFF => {
                // This memory range is not used by the Game Boy hardware.
                // Intentionally not implemented as its function is not defined.
                panic!("unimplemented");
            }
            0xFF00..=0xFF7F => {
                self.write_register(address, value);
            }
            0xFF80..=0xFFFE => {
                self.internal_memory[address - 0xFF80] = value;
            }
            0xFFFF => {
                self.registers.ie.from_byte(value);
            }
            _ => panic!("unimplemented address space!"),
        }
    }

    fn write_register(&mut self, address: usize, value: u8) {
        match address {
            0xFF00 => self.registers.p1 = value,
            0xFF01 => self.registers.sb = value,
            0xFF02 => self.registers.sc = value,
            0xFF04 => {
                // Writing any value to DIV resets the timer counter
                self.timer_counter = 0;
            }
            0xFF05 => self.set_tima_value(value),
            0xFF06 => self.registers.tma = value,
            0xFF07 => {
                self.registers.tac = TimerControl::from_byte(value);
                self.set_tima_value(self.registers.tma);
            }
            0xFF40 => {
                // LCDC - LCD Control
                self.vram.lcdc.from_byte(value);
            }
            0xFF41 => {
                // STAT - LCD Status
                self.vram.stat.from_byte(value);
            }
            0xFF42 => self.vram.scy = value,
            0xFF43 => self.vram.scx = value,
            0xFF44 => {
                // LY is read-only, writing does nothing
            }
            0xFF45 => self.vram.lyc = value,
            0xFF46 => {
                // DMA
                self.dma(value);
            }
            0xFF47 => self.vram.bgp.from_byte(value),
            0xFF48 => self.vram.obp0.from_byte(value),
            0xFF49 => self.vram.obp1.from_byte(value),
            0xFF4A => self.vram.wy = value,
            0xFF4B => self.vram.wx = value,
            0xFF4D => self.registers.key1 = value,
            0xFF4F => self.vram.set_vbk(value),
            0xFF51 => self.registers.hdma1 = value,
            0xFF52 => self.registers.hdma2 = value,
            0xFF53 => self.registers.hdma3 = value,
            0xFF54 => self.registers.hdma4 = value,
            0xFF55 => {
                // HDMA - VRAM DMA
                self.hdma(value);
            }
            0xFF56 => self.registers.rp = value,
            0xFF70 => self.registers.svbk = value,
            _ => panic!("unimplemented!"),
        }
    }

    fn read_register(&self, address: usize) -> u8 {
        match address {
            0xFF00 => self.registers.p1,
            0xFF01 => self.registers.sb,
            0xFF02 => self.registers.sc,
            0xFF04 => {
                // DIV is the upper 8 bits of the 16-bit timer counter
                (self.timer_counter >> 8) as u8
            }
            0xFF05 => {
                match self.registers.tac.timer_select {
                    0 => {
                        // 4096 Hz
                        (self.tima_counter >> 10) as u8
                    }
                    1 => {
                        // 262144 Hz
                        (self.tima_counter >> 4) as u8
                    }
                    2 => {
                        // 65536 Hz
                        (self.tima_counter >> 6) as u8
                    }
                    3 => {
                        // 16384 Hz
                        (self.tima_counter >> 8) as u8
                    }
                    _ => unreachable!(),
                }
            }
            0xFF06 => self.registers.tma,
            0xFF07 => self.registers.tac.to_byte(),
            0xFF40 => self.vram.lcdc.to_byte(),
            0xFF41 => self.vram.stat.to_byte(self.vram.ly, self.vram.lyc),
            0xFF42 => self.vram.scy,
            0xFF43 => self.vram.scx,
            0xFF44 => self.vram.ly,
            0xFF45 => self.vram.lyc,
            0xFF47 => self.vram.bgp.to_byte(),
            0xFF48 => self.vram.obp0.to_byte(),
            0xFF49 => self.vram.obp1.to_byte(),
            0xFF4A => self.vram.wy,
            0xFF4B => self.vram.wx,
            0xFF4D => self.registers.key1,
            0xFF4F => self.vram.get_vbk(),
            0xFF51 => self.registers.hdma1,
            0xFF52 => self.registers.hdma2,
            0xFF53 => self.registers.hdma3,
            0xFF54 => self.registers.hdma4,
            0xFF56 => self.registers.rp,
            0xFF70 => self.registers.svbk,
            _ => panic!("unimplemented!"),
        }
    }

    fn dma(&mut self, value: u8) {
        // a lazy OAM DMA - this is done instantaneously in terms of machine ticks
        // a proper implementation will be performed asynchronously with regular code
        // DMA copies 160 bytes (40 sprites × 4 bytes each) from source to OAM
        let start_address = (value as u16) << 8;
        for sprite_index in 0..40 {
            let sprite_address = start_address + (sprite_index as u16 * 4);
            let y_pos = self.read(sprite_address);
            let x_pos = self.read(sprite_address + 1);
            let tile_number = self.read(sprite_address + 2);
            let flags = self.read(sprite_address + 3);
            let sprite = &mut self.oam[sprite_index];
            sprite.y = y_pos;
            sprite.x = x_pos;
            sprite.tile_number = tile_number;
            sprite.flags = crate::sprite::SpriteFlags::from_byte(flags);
        }
    }

    fn hdma(&mut self, value: u8) {
        // Extract transfer mode and length from value
        let hblank_mode = (value & 0x80) != 0; // Bit 7: 0=General Purpose, 1=H-Blank
        let length = (value & 0x7F) as u16; // Bits 0-6: Transfer length
        
        // TODO: Implement HDMA transfer
        // HDMA transfers data from source (hdma1/hdma2) to VRAM destination (hdma3/hdma4)
    }

    fn read_oam(&self, address: usize) -> u8 {
        let sprite_num = (address as u8) >> 2;
        let sprite_index = sprite_num as usize;
        let sprite = &self.oam[sprite_index];
        let sprite_field_index = (address as u8) & 0x3;

        match sprite_field_index {
            0 => sprite.y,
            1 => sprite.x,
            2 => sprite.tile_number,
            3 => sprite.flags.to_byte(),
            _ => unreachable!(),
        }
    }

    fn write_oam(&mut self, address: usize, value: u8) {
        let sprite_num = (address as u8) >> 2;
        let sprite_index = sprite_num as usize;
        let sprite = &mut self.oam[sprite_index];
        let sprite_field_index = (address as u8) & 0x3;

        match sprite_field_index {
            0 => sprite.y = value,
            1 => sprite.x = value,
            2 => sprite.tile_number = value,
            3 => sprite.flags = crate::sprite::SpriteFlags::from_byte(value),
            _ => unreachable!(),
        }
    }

    /// Update timer registers based on the number of elapsed cycles
    pub fn tick(&mut self, cycles: u32) {
        self.timer_counter = self.timer_counter.wrapping_add(cycles as u16);
        if self.registers.tac.timer_started {
            self.tima_counter = self.tima_counter.wrapping_add(cycles);
        }
    }

    fn detect_tima_overflow(&self) -> bool {
        let shifted = match self.registers.tac.timer_select {
            0 => self.tima_counter >> 10, // 4096 Hz
            1 => self.tima_counter >> 4,  // 262144 Hz
            2 => self.tima_counter >> 6,  // 65536 Hz
            3 => self.tima_counter >> 8,  // 16384 Hz
            _ => unreachable!(),
        } as u16;

        (shifted & 0xFF00) != 0
    }

    /// Set TIMA to a specific value by updating tima_counter
    fn set_tima_value(&mut self, value: u8) {
        let shift_amount = match self.registers.tac.timer_select {
            0 => 10, // 4096 Hz
            1 => 4,  // 262144 Hz
            2 => 6,  // 65536 Hz
            3 => 8,  // 16384 Hz
            _ => unreachable!(),
        };

        // Set tima_counter so that (tima_counter >> shift_amount) equals value
        self.tima_counter = (value as u32) << shift_amount;
    }

    /// Check for TIMA overflow and handle it by reloading from TMA
    fn check_and_handle_tima_overflow(&mut self) {
        if self.detect_tima_overflow() {
            // Reload TIMA from TMA
            self.set_tima_value(self.registers.tma);

            // TODO: Trigger timer interrupt
        }
    }

    /// Get a reference to a sprite in OAM (for testing/debugging)
    #[cfg(test)]
    pub fn get_sprite(&self, index: usize) -> &Sprite {
        &self.oam[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::VRAM;

    fn setup_mmu() -> MMU {
        MMU::new_with_mbc3()
    }

    #[test]
    fn test_dma_transfers_sprite_data() {
        let mut mmu = setup_mmu();

        // Write sprite data to working RAM at 0xC000
        // Sprite 0: Y=16, X=32, Tile=0x10, Flags=0x00
        mmu.write(0xC000, 16); // Y
        mmu.write(0xC001, 32); // X
        mmu.write(0xC002, 0x10); // Tile number
        mmu.write(0xC003, 0x00); // Flags (no flags set)

        // Sprite 1: Y=24, X=48, Tile=0x20, Flags=0x80 (priority)
        mmu.write(0xC004, 24);
        mmu.write(0xC005, 48);
        mmu.write(0xC006, 0x20);
        mmu.write(0xC007, 0x80); // Priority flag set

        // Sprite 2: Y=32, X=64, Tile=0x30, Flags=0x60 (y_flip + x_flip)
        mmu.write(0xC008, 32);
        mmu.write(0xC009, 64);
        mmu.write(0xC00A, 0x30);
        mmu.write(0xC00B, 0x60); // Y flip and X flip

        // Trigger DMA from 0xC000 (write 0xC0 to 0xFF46)
        mmu.write(0xFF46, 0xC0);

        // Verify sprite 0
        let sprite0 = mmu.get_sprite(0);
        assert_eq!(sprite0.y, 16);
        assert_eq!(sprite0.x, 32);
        assert_eq!(sprite0.tile_number, 0x10);
        assert!(!sprite0.flags.priority);
        assert!(!sprite0.flags.y_flip);
        assert!(!sprite0.flags.x_flip);

        // Verify sprite 1
        let sprite1 = mmu.get_sprite(1);
        assert_eq!(sprite1.y, 24);
        assert_eq!(sprite1.x, 48);
        assert_eq!(sprite1.tile_number, 0x20);
        assert!(sprite1.flags.priority);

        // Verify sprite 2
        let sprite2 = mmu.get_sprite(2);
        assert_eq!(sprite2.y, 32);
        assert_eq!(sprite2.x, 64);
        assert_eq!(sprite2.tile_number, 0x30);
        assert!(sprite2.flags.y_flip);
        assert!(sprite2.flags.x_flip);
    }

    #[test]
    fn test_dma_transfers_all_40_sprites() {
        let mut mmu = setup_mmu();

        // Write unique data for all 40 sprites to working RAM
        for i in 0..40u8 {
            let base = 0xC000 + (i as u16 * 4);
            mmu.write(base, i); // Y = sprite index
            mmu.write(base + 1, i + 100); // X = sprite index + 100
            mmu.write(base + 2, i + 50); // Tile = sprite index + 50
            mmu.write(base + 3, 0x00); // No flags
        }

        // Trigger DMA
        mmu.write(0xFF46, 0xC0);

        // Verify all 40 sprites were transferred
        for i in 0..40usize {
            let sprite = mmu.get_sprite(i);
            assert_eq!(sprite.y, i as u8, "Sprite {} Y mismatch", i);
            assert_eq!(sprite.x, (i + 100) as u8, "Sprite {} X mismatch", i);
            assert_eq!(
                sprite.tile_number,
                (i + 50) as u8,
                "Sprite {} tile mismatch",
                i
            );
        }
    }

    #[test]
    fn test_dma_sprite_flags_parsing() {
        let mut mmu = setup_mmu();

        // Test all flag combinations
        // Sprite 0: All flags clear
        mmu.write(0xC000, 0);
        mmu.write(0xC001, 0);
        mmu.write(0xC002, 0);
        mmu.write(0xC003, 0x00);

        // Sprite 1: Priority only (bit 7)
        mmu.write(0xC004, 0);
        mmu.write(0xC005, 0);
        mmu.write(0xC006, 0);
        mmu.write(0xC007, 0x80);

        // Sprite 2: Y flip only (bit 6)
        mmu.write(0xC008, 0);
        mmu.write(0xC009, 0);
        mmu.write(0xC00A, 0);
        mmu.write(0xC00B, 0x40);

        // Sprite 3: X flip only (bit 5)
        mmu.write(0xC00C, 0);
        mmu.write(0xC00D, 0);
        mmu.write(0xC00E, 0);
        mmu.write(0xC00F, 0x20);

        // Sprite 4: Palette 1 (bit 4)
        mmu.write(0xC010, 0);
        mmu.write(0xC011, 0);
        mmu.write(0xC012, 0);
        mmu.write(0xC013, 0x10);

        // Sprite 5: All flags set
        mmu.write(0xC014, 0);
        mmu.write(0xC015, 0);
        mmu.write(0xC016, 0);
        mmu.write(0xC017, 0xF0);

        // Trigger DMA
        mmu.write(0xFF46, 0xC0);

        // Verify flags
        let s0 = mmu.get_sprite(0);
        assert!(
            !s0.flags.priority && !s0.flags.y_flip && !s0.flags.x_flip && s0.flags.palette == 0
        );

        let s1 = mmu.get_sprite(1);
        assert!(s1.flags.priority);
        assert!(!s1.flags.y_flip);

        let s2 = mmu.get_sprite(2);
        assert!(s2.flags.y_flip);
        assert!(!s2.flags.x_flip);

        let s3 = mmu.get_sprite(3);
        assert!(s3.flags.x_flip);
        assert!(!s3.flags.y_flip);

        let s4 = mmu.get_sprite(4);
        assert_eq!(s4.flags.palette, 1);

        let s5 = mmu.get_sprite(5);
        assert!(s5.flags.priority && s5.flags.y_flip && s5.flags.x_flip && s5.flags.palette == 1);
    }

    #[test]
    fn test_div_register_starts_at_zero() {
        let mmu = setup_mmu();
        assert_eq!(mmu.read(0xFF04), 0);
    }

    #[test]
    fn test_div_register_increments_after_256_cycles() {
        let mut mmu = setup_mmu();

        // DIV is upper 8 bits of timer_counter, so it increments every 256 cycles
        assert_eq!(mmu.read(0xFF04), 0);

        // After 255 cycles, DIV should still be 0
        mmu.tick(255);
        assert_eq!(mmu.read(0xFF04), 0);

        // After 1 more cycle (256 total), DIV should be 1
        mmu.tick(1);
        assert_eq!(mmu.read(0xFF04), 1);
    }

    #[test]
    fn test_div_register_increments_correctly() {
        let mut mmu = setup_mmu();

        // Tick 512 cycles, DIV should be 2
        mmu.tick(255);
        mmu.tick(255);
        mmu.tick(2);
        assert_eq!(mmu.read(0xFF04), 2);

        // Tick another 256 cycles, DIV should be 3
        mmu.tick(128);
        mmu.tick(128);
        assert_eq!(mmu.read(0xFF04), 3);
    }

    #[test]
    fn test_div_register_wraps_at_255() {
        let mut mmu = setup_mmu();

        // Set timer_counter to just below where DIV would wrap
        // DIV = 255 when timer_counter is 0xFF00-0xFFFF
        for _ in 0..255 {
            mmu.tick(255);
            mmu.tick(1);
        }
        assert_eq!(mmu.read(0xFF04), 255);

        // One more increment should wrap DIV back to 0
        mmu.tick(255);
        mmu.tick(1);
        assert_eq!(mmu.read(0xFF04), 0);
    }

    #[test]
    fn test_writing_to_div_resets_timer_counter() {
        let mut mmu = setup_mmu();

        // Tick some cycles so DIV is non-zero
        mmu.tick(255);
        mmu.tick(255);
        mmu.tick(255);
        mmu.tick(255);
        assert_eq!(mmu.read(0xFF04), 3);

        // Writing any value to DIV should reset it to 0
        mmu.write(0xFF04, 0x42);
        assert_eq!(mmu.read(0xFF04), 0);

        // Timer should start counting from 0 again
        mmu.tick(255);
        mmu.tick(1);
        assert_eq!(mmu.read(0xFF04), 1);
    }

    #[test]
    fn test_writing_any_value_to_div_resets_it() {
        let mut mmu = setup_mmu();

        // Get DIV to a known non-zero value
        mmu.tick(255);
        mmu.tick(255);
        assert_eq!(mmu.read(0xFF04), 1);

        // Writing 0 should reset
        mmu.write(0xFF04, 0x00);
        assert_eq!(mmu.read(0xFF04), 0);

        // Get DIV non-zero again
        mmu.tick(255);
        mmu.tick(1);
        assert_eq!(mmu.read(0xFF04), 1);

        // Writing 0xFF should also reset
        mmu.write(0xFF04, 0xFF);
        assert_eq!(mmu.read(0xFF04), 0);
    }

    #[test]
    fn test_tima_overflow_detection_with_tac_0() {
        let mut mmu = setup_mmu();

        // Set TAC timer_select to 0 (4096 Hz, shift >> 10)
        mmu.write(0xFF07, 0b100); // timer_select = 0, timer_started = false

        // For TAC=0, we shift by 10, so to get a value in the 0x01FF00 range after shifting,
        // we need tima_counter to have bits 18-26 set
        // Let's tick enough to set bit 18 (after shift >> 10, this becomes bit 8)
        let cycles = 1 << 18;
        mmu.tick(cycles - 1);
        assert!(!mmu.detect_tima_overflow());
        mmu.tick(1);

        assert!(mmu.detect_tima_overflow());
    }

    #[test]
    fn test_tima_overflow_detection_with_tac_1() {
        let mut mmu = setup_mmu();

        // Set TAC timer_select to 1 (262144 Hz, shift >> 4)
        mmu.write(0xFF07, 0b101); // timer_select = 1, timer_started = false

        // For TAC=1, we shift by 4, so to get bit 8 set after shifting,
        // we need bit 12 set in tima_counter
        let cycles = 1 << 12;
        mmu.tick(cycles - 1);
        assert!(!mmu.detect_tima_overflow());
        mmu.tick(1);

        assert!(mmu.detect_tima_overflow());
    }

    #[test]
    fn test_tima_overflow_detection_with_tac_2() {
        let mut mmu = setup_mmu();

        // Set TAC timer_select to 2 (65536 Hz, shift >> 6)
        mmu.write(0xFF07, 0b110); // timer_select = 2, timer_started = false

        // For TAC=2, we shift by 6, so to get bit 8 set after shifting,
        // we need bit 14 set in tima_counter
        let cycles = 1 << 14;
        mmu.tick(cycles - 1);
        assert!(!mmu.detect_tima_overflow());
        mmu.tick(1);

        assert!(mmu.detect_tima_overflow());
    }

    #[test]
    fn test_tima_overflow_detection_with_tac_3() {
        let mut mmu = setup_mmu();

        // Set TAC timer_select to 3 (16384 Hz, shift >> 8)
        mmu.write(0xFF07, 0b111); // timer_select = 3, timer_started = false

        // For TAC=3, we shift by 8, so to get bit 8 set after shifting,
        // we need bit 16 set in tima_counter
        let cycles = 1 << 16;
        mmu.tick(cycles - 1);
        assert!(!mmu.detect_tima_overflow());
        mmu.tick(1);

        assert!(mmu.detect_tima_overflow());
    }

    #[test]
    fn test_check_and_handle_tima_overflow_reloads_from_tma() {
        let mut mmu = setup_mmu();

        // Set TMA to a known value
        mmu.write(0xFF06, 0x42);

        // Set TAC timer_select to 0 (4096 Hz, shift >> 10), timer enabled
        // Note: Writing TAC currently resets TIMA to TMA (0x42)
        mmu.write(0xFF07, 0b100);

        // Verify TIMA starts at TMA value after TAC write
        assert_eq!(mmu.read(0xFF05), 0x42);

        // Calculate cycles needed to go from 0x42 to overflow (0x100)
        // We need (0x100 - 0x42) = 0xBE = 190 TIMA increments
        // For TAC=0, each TIMA increment is 1024 cycles (2^10)
        let tima_increments_to_overflow = 0x100 - 0x42;
        let cycles_per_increment = 1 << 10;
        let cycles_to_overflow = tima_increments_to_overflow * cycles_per_increment;

        // Tick to just before overflow
        mmu.tick(cycles_to_overflow - 1);
        assert_eq!(mmu.read(0xFF05), 0xFF); // TIMA should be at max
        assert!(!mmu.detect_tima_overflow());

        // Tick to trigger overflow
        mmu.tick(1);
        assert!(mmu.detect_tima_overflow());

        // Handle the overflow
        mmu.check_and_handle_tima_overflow();

        // TIMA should now be reloaded from TMA
        assert_eq!(mmu.read(0xFF05), 0x42);
        assert!(!mmu.detect_tima_overflow());
    }

    #[test]
    fn test_check_and_handle_tima_overflow_with_tac_1() {
        let mut mmu = setup_mmu();

        // Set TMA to a different value
        mmu.write(0xFF06, 0xA5);

        // Set TAC timer_select to 1 (262144 Hz, shift >> 4)
        mmu.write(0xFF07, 0b001);

        // Tick to trigger overflow
        let cycles = 1 << 12;
        mmu.tick(cycles);

        // Handle the overflow
        mmu.check_and_handle_tima_overflow();

        // TIMA should be reloaded from TMA
        assert_eq!(mmu.read(0xFF05), 0xA5);
        assert!(!mmu.detect_tima_overflow());
    }

    #[test]
    fn test_check_and_handle_tima_overflow_with_tma_zero() {
        let mut mmu = setup_mmu();

        // Set TMA to 0
        mmu.write(0xFF06, 0x00);

        // Set TAC timer_select to 2 (65536 Hz, shift >> 6)
        mmu.write(0xFF07, 0b010);

        // Tick to trigger overflow
        let cycles = 1 << 14;
        mmu.tick(cycles);

        // Handle the overflow
        mmu.check_and_handle_tima_overflow();

        // TIMA should be reloaded to 0
        assert_eq!(mmu.read(0xFF05), 0x00);
        assert!(!mmu.detect_tima_overflow());
    }

    #[test]
    fn test_check_and_handle_tima_overflow_with_tma_max() {
        let mut mmu = setup_mmu();

        // Set TMA to max value
        mmu.write(0xFF06, 0xFF);

        // Set TAC timer_select to 3 (16384 Hz, shift >> 8)
        mmu.write(0xFF07, 0b011);

        // Tick to trigger overflow
        let cycles = 1 << 16;
        mmu.tick(cycles);

        // Handle the overflow
        mmu.check_and_handle_tima_overflow();

        // TIMA should be reloaded to 0xFF
        assert_eq!(mmu.read(0xFF05), 0xFF);
        assert!(!mmu.detect_tima_overflow());
    }

    #[test]
    fn test_tima_does_not_advance_when_timer_disabled() {
        let mut mmu = setup_mmu();

        // Set TAC with timer_started = false (bit 2 not set)
        mmu.write(0xFF07, 0b000); // timer_select = 0, timer_started = false

        // TIMA should start at 0
        assert_eq!(mmu.read(0xFF05), 0);

        // Tick a significant number of cycles
        mmu.tick(1024);

        // TIMA should still be 0 since timer is disabled
        // TODO: This test will fail until we implement the timer enable/disable logic
        assert_eq!(mmu.read(0xFF05), 0);
    }

    #[test]
    fn test_tima_advances_when_timer_enabled() {
        let mut mmu = setup_mmu();

        // Set TAC with timer_started = true (bit 2 set)
        mmu.write(0xFF07, 0b100); // timer_select = 0, timer_started = true

        // TIMA should start at 0
        assert_eq!(mmu.read(0xFF05), 0);

        // Tick enough cycles to increment TIMA (for TAC=0, shift >> 10)
        mmu.tick(1024); // This should increment TIMA by 1

        // TIMA should have advanced
        // TODO: This test will fail until we implement the timer enable/disable logic
        assert_eq!(mmu.read(0xFF05), 1);
    }

    #[test]
    fn test_tima_stops_advancing_when_timer_disabled_mid_count() {
        let mut mmu = setup_mmu();

        // Enable timer and tick some cycles
        mmu.write(0xFF07, 0b100); // timer_select = 0, timer_started = true
        mmu.tick(1024); // TIMA = 1

        // Disable timer
        mmu.write(0xFF07, 0b000); // timer_select = 0, timer_started = false

        let tima_before = mmu.read(0xFF05);

        // Tick more cycles
        mmu.tick(2048);

        // TIMA should not have changed
        // TODO: This test will fail until we implement the timer enable/disable logic
        assert_eq!(mmu.read(0xFF05), tima_before);
    }

    #[test]
    fn test_read_oam_sprite_y() {
        let mut mmu = setup_mmu();
        // Write to sprite 0's Y position (address 0xFE00)
        mmu.write(0xFE00, 42);
        assert_eq!(mmu.read(0xFE00), 42);
    }

    #[test]
    fn test_read_oam_sprite_x() {
        let mut mmu = setup_mmu();
        // Write to sprite 0's X position (address 0xFE01)
        mmu.write(0xFE01, 100);
        assert_eq!(mmu.read(0xFE01), 100);
    }

    #[test]
    fn test_read_oam_sprite_tile_number() {
        let mut mmu = setup_mmu();
        // Write to sprite 0's tile number (address 0xFE02)
        mmu.write(0xFE02, 0x42);
        assert_eq!(mmu.read(0xFE02), 0x42);
    }

    #[test]
    fn test_read_oam_sprite_flags() {
        let mut mmu = setup_mmu();
        // Write to sprite 0's flags (address 0xFE03)
        mmu.write(0xFE03, 0xE0); // Priority, Y-flip, X-flip set
        assert_eq!(mmu.read(0xFE03), 0xE0);
    }

    #[test]
    fn test_write_read_oam_all_fields_sprite_0() {
        let mut mmu = setup_mmu();

        // Sprite 0 starts at 0xFE00
        mmu.write(0xFE00, 16); // Y
        mmu.write(0xFE01, 32); // X
        mmu.write(0xFE02, 0x10); // Tile
        mmu.write(0xFE03, 0x80); // Flags

        assert_eq!(mmu.read(0xFE00), 16);
        assert_eq!(mmu.read(0xFE01), 32);
        assert_eq!(mmu.read(0xFE02), 0x10);
        assert_eq!(mmu.read(0xFE03), 0x80);
    }

    #[test]
    fn test_write_read_oam_sprite_5() {
        let mut mmu = setup_mmu();

        // Sprite 5 starts at 0xFE00 + (5 * 4) = 0xFE14
        mmu.write(0xFE14, 50); // Y
        mmu.write(0xFE15, 60); // X
        mmu.write(0xFE16, 0x25); // Tile
        mmu.write(0xFE17, 0x40); // Flags

        assert_eq!(mmu.read(0xFE14), 50);
        assert_eq!(mmu.read(0xFE15), 60);
        assert_eq!(mmu.read(0xFE16), 0x25);
        assert_eq!(mmu.read(0xFE17), 0x40);
    }

    #[test]
    fn test_write_read_oam_last_sprite() {
        let mut mmu = setup_mmu();

        // Sprite 39 (last sprite) starts at 0xFE00 + (39 * 4) = 0xFE9C
        mmu.write(0xFE9C, 144); // Y
        mmu.write(0xFE9D, 160); // X
        mmu.write(0xFE9E, 0xFF); // Tile
        mmu.write(0xFE9F, 0xF0); // Flags

        assert_eq!(mmu.read(0xFE9C), 144);
        assert_eq!(mmu.read(0xFE9D), 160);
        assert_eq!(mmu.read(0xFE9E), 0xFF);
        assert_eq!(mmu.read(0xFE9F), 0xF0);
    }

    #[test]
    fn test_oam_write_overwrites_previous_value() {
        let mut mmu = setup_mmu();

        // Write initial values to sprite 10 (0xFE00 + 10 * 4 = 0xFE28)
        mmu.write(0xFE28, 100);
        assert_eq!(mmu.read(0xFE28), 100);

        // Overwrite with new value
        mmu.write(0xFE28, 200);
        assert_eq!(mmu.read(0xFE28), 200);
    }

    #[test]
    fn test_oam_flags_roundtrip() {
        let mut mmu = setup_mmu();

        // Test various flag combinations
        let test_flags = vec![0x00, 0x10, 0x20, 0x40, 0x80, 0xF0, 0xFF];

        for (i, &flags) in test_flags.iter().enumerate() {
            let addr = 0xFE03 + (i as u16 * 4); // Flags field of each sprite
            mmu.write(addr, flags);
            assert_eq!(
                mmu.read(addr),
                flags,
                "Flags roundtrip failed for 0x{:02X}",
                flags
            );
        }
    }
}
