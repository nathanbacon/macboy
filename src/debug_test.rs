#[cfg(test)]
mod debug_tests {
    use crate::cpu_comprehensive_tests::setup_cpu;
    use crate::opcodes::Opcode;

    #[test]
    fn debug_ld_b_n() {
        let mut cpu = setup_cpu();

        // Set up memory: immediate value at PC
        println!("Writing 0x69 to memory at 0x0000");
        cpu.mmu.write(0x0000, 0x69);
        println!(
            "Memory at 0x0000 after write: {:#04x}",
            cpu.mmu.read(0x0000)
        );

        // Try different addresses
        cpu.mmu.write(0x8000, 0x69);
        println!(
            "Memory at 0x8000 after write: {:#04x}",
            cpu.mmu.read(0x8000)
        );

        // Set PC to a different address that might be writable
        cpu.registers.pc = 0x8000;

        println!(
            "Before: B = {:#04x}, PC = {:#06x}, ticks = {}",
            cpu.registers.b, cpu.registers.pc, cpu.ticks
        );
        println!("Memory at PC: {:#04x}", cpu.mmu.read(cpu.registers.pc));

        // Call LD B,n (0x06)
        cpu.call(0x06);

        println!(
            "After: B = {:#04x}, PC = {:#06x}, ticks = {}",
            cpu.registers.b, cpu.registers.pc, cpu.ticks
        );
    }
}
