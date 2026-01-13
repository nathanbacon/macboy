use macboy_core::utility::ui_state::UIState;
use macboy_core::{mbc::{MBC3, MBC}, cpu::CPU, gpu::VRAM, mmu::MMU};

use std::env;
use std::fs::File;
use std::io::Read;
use std::sync::mpsc;

fn main() {
    println!("Hello, world!");

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Provide file path");
        return;
    }

    let file_path = &args[1];

    let mut file = match File::open(file_path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Error opening file: {}", error);
            return;
        }
    };

    let mut rom_data = Vec::new();
    if let Err(error) = file.read_to_end(&mut rom_data) {
        eprintln!("Error reading file: {}", error);
        return;
    }

    // Create MBC3 from ROM data (assumes MBC3 for now)
    let mbc3 = MBC3::from_rom(&rom_data);
    let gpu = VRAM::new();
    let mmu = MMU::new(gpu, Box::new(mbc3));
    let _cpu = CPU::new(mmu);

    let (_tx, _rx) = mpsc::channel::<UIState>();
}
