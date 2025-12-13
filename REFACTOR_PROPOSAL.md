# MBC Template Refactoring Proposal

## Problem

The current generic `T: MBC` parameter creates cascading complexity:

- Every struct must be generic over MBC type
- Function tables become complex with generic closures
- WebAssembly exports are difficult to manage
- Code duplication across MBC implementations

## Solution: Dynamic Dispatch with trait objects

### Option 1: Box<dyn MBC> (Recommended)

```rust
pub struct MMU<'a> {
    vram: &'a mut VRAM,
    mbc: Box<dyn MBC>,  // Instead of T: MBC
    working_memory: Box<[u8; 0x2000]>,
    oam: Box<[Sprite; 40]>,
    interrupts: Interrupts,
}

pub struct CPU<'a> {
    pub registers: Registers,
    pub mmu: &'a mut MMU<'a>,  // No more template parameter
    table: Vec<fn(&mut CPU)>,  // Simplified function signatures
    extended_table: Vec<fn(&mut CPU)>,
    interrupt_enabled: bool,
    prefix_mode: bool,
    pub ticks: u64,
    interrupts: Interrupts,
}
```

### Benefits:

1. **Eliminates template cascade**: Only MBC trait needs to be object-safe
2. **Simpler APIs**: `CPU::new(mmu)` instead of `CPU<MBC3>::new(mmu)`
3. **WebAssembly friendly**: No generic types in public interface
4. **Runtime flexibility**: Can swap MBC implementations dynamically

### Performance Impact:

- Minimal overhead: Virtual function calls only for memory access
- Memory overhead: One pointer + vtable per MBC instance
- GameBoy emulation is not performance-critical for this overhead

### Implementation Steps:

1. Make MBC trait object-safe (remove `Self` parameters if any)
2. Update MMU to use `Box<dyn MBC>`
3. Remove template parameters from CPU, Gameboy
4. Simplify function tables and instruction implementations
5. Update constructors and WebAssembly interface

### Option 2: Enum-based dispatch

```rust
pub enum MBCType {
    MBC0(MBC0),
    MBC1(MBC1),
    MBC3(MBC3),
}

impl MBC for MBCType {
    fn read(&self, address: usize) -> u8 {
        match self {
            MBCType::MBC0(mbc) => mbc.read(address),
            MBCType::MBC1(mbc) => mbc.read(address),
            MBCType::MBC3(mbc) => mbc.read(address),
        }
    }
    // ... other methods
}
```

### Benefits of Enum approach:

- Zero runtime overhead
- Pattern matching ensures exhaustive handling
- No heap allocation for MBC

### Drawbacks:

- Must modify enum for new MBC types
- Less extensible than trait objects

## Recommendation

Use **Option 1 (Box<dyn MBC>)** because:

1. The performance overhead is negligible for emulation
2. It provides the cleanest API surface
3. It's most compatible with WebAssembly exports
4. It allows runtime MBC type selection
5. It eliminates the template cascade completely

Would you like me to implement this refactoring?
