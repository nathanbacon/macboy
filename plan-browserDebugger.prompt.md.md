## Plan: Browser-Based Game Boy Debugger

A browser-based debugger already has a solid foundation with the existing `GameBoyDebugger` WASM class and [web/playground/index.html](web/playground/index.html). The plan focuses on adding ROM loading, custom instruction entry, and enhancing the UI with comprehensive register/memory views.

### Steps

1. **Add ROM loading to WASM API**: Extend `GameBoyDebugger` in [debug_api.rs](crates/macboy-wasm/src/debug_api.rs) with `load_rom(&[u8])` method that accepts file bytes and initializes the emulator with proper MBC detection from [cartridge.rs](crates/macboy-core/src/cartridge.rs).

2. **Add custom instruction entry**: Create `load_custom_instructions(&[u8], start_address)` method in the debug API that writes raw bytes to memory starting at a given address (default 0x0100), allowing users to enter hex opcodes directly.

3. **Implement run-until-breakpoint mode**: Add `run_until_breakpoint(max_cycles: u32) -> ExecutionResult` to [debug_api.rs](crates/macboy-wasm/src/debug_api.rs) that loops `step()` until hitting a breakpoint or cycle limit.

4. **Enhance web UI with file input**: Add ROM file picker and hex instruction textarea to [index.html](web/playground/index.html), using FileReader API to pass bytes to `load_rom()` or parse hex input for custom instructions.

5. **Build comprehensive register panel**: Expand the existing register display to show all registers (A, F, B, C, D, E, H, L, PC, SP) plus individual flag bits (Z, N, H, C) and cycle counter, using `get_registers()` which already returns this data.

6. **Create scrollable memory viewer**: Replace the basic 16-byte memory view with a paginated hex dump showing 256+ bytes at configurable start address, with address labels and ASCII representation.

### Further Considerations

1. **Disassembly view?** The existing `disassemble()` method has limited opcode coverage per [WEBASSEMBLY_DEBUG_SPEC.md](docs/WEBASSEMBLY_DEBUG_SPEC.md). Should we expand it to show decoded instructions alongside memory, or defer this? **Recommend: Basic disassembly first, expand later.**

2. **GPU/graphics state?** Current debug API doesn't expose VRAM or LCD registers. Add `get_gpu_state()` for debugging graphics issues? **Recommend: Add as separate enhancement after core debugger works.**

3. **UI framework choice?** The spec mentions potentially using React, but current [index.html](web/playground/index.html) is vanilla JS. **Recommend: Keep vanilla JS for simplicity, or use a lightweight option like Preact if state management becomes complex.**
