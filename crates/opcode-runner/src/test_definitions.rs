//! Test case definitions for opcodes
//!
//! This module defines specific test cases for each opcode kind.
//! Tests verify flag behavior with different input values.

use crate::OpcodeTestCase;

/// Get all defined test cases
pub fn get_all_tests() -> Vec<OpcodeTestCase> {
    let mut tests = Vec::new();
    
    tests.extend(inc_tests());
    tests.extend(dec_tests());
    tests.extend(add_tests());
    tests.extend(sub_tests());
    tests.extend(and_tests());
    tests.extend(or_tests());
    tests.extend(xor_tests());
    tests.extend(cp_tests());
    
    tests
}

// =============================================================================
// INC r - Increment register
// Flags: Z 0 H -
// =============================================================================

fn inc_tests() -> Vec<OpcodeTestCase> {
    vec![
        // INC A (0x3C)
        OpcodeTestCase::new(0x3C, "INC A: normal increment")
            .description("0x10 + 1 = 0x11, no flags")
            .a(0x10)
            .expect_a(0x11)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false),
            
        OpcodeTestCase::new(0x3C, "INC A: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .a(0x0F)
            .expect_a(0x10)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        OpcodeTestCase::new(0x3C, "INC A: overflow to zero")
            .description("0xFF + 1 = 0x00, zero and half-carry set")
            .a(0xFF)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(true),
            
        OpcodeTestCase::new(0x3C, "INC A: half-carry boundary 2F")
            .description("0x2F + 1 = 0x30, half-carry set")
            .a(0x2F)
            .expect_a(0x30)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        // INC B (0x04)
        OpcodeTestCase::new(0x04, "INC B: normal increment")
            .description("0x10 + 1 = 0x11, no flags")
            .b(0x10)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false),
            
        OpcodeTestCase::new(0x04, "INC B: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .b(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        OpcodeTestCase::new(0x04, "INC B: overflow to zero")
            .description("0xFF + 1 = 0x00, zero and half-carry set")
            .b(0xFF)
            .expect_z(true)
            .expect_n(false)
            .expect_h(true),
            
        // INC C (0x0C)
        OpcodeTestCase::new(0x0C, "INC C: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .c(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        // INC D (0x14)
        OpcodeTestCase::new(0x14, "INC D: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .d(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        // INC E (0x1C)
        OpcodeTestCase::new(0x1C, "INC E: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .e(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        // INC H (0x24)
        OpcodeTestCase::new(0x24, "INC H: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .h(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
            
        // INC L (0x2C)
        OpcodeTestCase::new(0x2C, "INC L: half-carry")
            .description("0x0F + 1 = 0x10, half-carry set")
            .l(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true),
    ]
}

// =============================================================================
// DEC r - Decrement register
// Flags: Z 1 H -
// =============================================================================

fn dec_tests() -> Vec<OpcodeTestCase> {
    vec![
        // DEC A (0x3D)
        OpcodeTestCase::new(0x3D, "DEC A: normal decrement")
            .description("0x10 - 1 = 0x0F, no special flags")
            .a(0x10)
            .expect_a(0x0F)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true),  // Half-borrow when lower nibble goes 0->F
            
        OpcodeTestCase::new(0x3D, "DEC A: no half-borrow")
            .description("0x11 - 1 = 0x10, no half-borrow")
            .a(0x11)
            .expect_a(0x10)
            .expect_z(false)
            .expect_n(true)
            .expect_h(false),
            
        OpcodeTestCase::new(0x3D, "DEC A: result is zero")
            .description("0x01 - 1 = 0x00, zero flag set")
            .a(0x01)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(true)
            .expect_h(false),
            
        OpcodeTestCase::new(0x3D, "DEC A: underflow")
            .description("0x00 - 1 = 0xFF, half-borrow set")
            .a(0x00)
            .expect_a(0xFF)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true),
            
        // DEC B (0x05)
        OpcodeTestCase::new(0x05, "DEC B: half-borrow")
            .description("0x10 - 1 = 0x0F, half-borrow set")
            .b(0x10)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true),
            
        OpcodeTestCase::new(0x05, "DEC B: result is zero")
            .description("0x01 - 1 = 0x00, zero flag set")
            .b(0x01)
            .expect_z(true)
            .expect_n(true)
            .expect_h(false),
    ]
}

// =============================================================================
// ADD A,r - Add register to A
// Flags: Z 0 H C
// =============================================================================

fn add_tests() -> Vec<OpcodeTestCase> {
    vec![
        // ADD A,A (0x87)
        OpcodeTestCase::new(0x87, "ADD A,A: normal addition")
            .description("0x10 + 0x10 = 0x20")
            .a(0x10)
            .expect_a(0x20)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0x87, "ADD A,A: half-carry")
            .description("0x08 + 0x08 = 0x10, half-carry set")
            .a(0x08)
            .expect_a(0x10)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
            
        OpcodeTestCase::new(0x87, "ADD A,A: carry")
            .description("0x80 + 0x80 = 0x00, carry and zero set")
            .a(0x80)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(false)
            .expect_c(true),
            
        OpcodeTestCase::new(0x87, "ADD A,A: both carries")
            .description("0x88 + 0x88 = 0x10, both carries set")
            .a(0x88)
            .expect_a(0x10)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true)
            .expect_c(true),
            
        // ADD A,B (0x80)
        OpcodeTestCase::new(0x80, "ADD A,B: normal addition")
            .description("0x10 + 0x05 = 0x15")
            .a(0x10)
            .b(0x05)
            .expect_a(0x15)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0x80, "ADD A,B: half-carry")
            .description("0x0F + 0x01 = 0x10, half-carry")
            .a(0x0F)
            .b(0x01)
            .expect_a(0x10)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
            
        OpcodeTestCase::new(0x80, "ADD A,B: carry")
            .description("0xFF + 0x01 = 0x00, carry and zero")
            .a(0xFF)
            .b(0x01)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(true)
            .expect_c(true),
    ]
}

// =============================================================================
// SUB r - Subtract register from A
// Flags: Z 1 H C
// =============================================================================

fn sub_tests() -> Vec<OpcodeTestCase> {
    vec![
        // SUB A (0x97) - A - A always = 0
        OpcodeTestCase::new(0x97, "SUB A: self-subtract is zero")
            .description("A - A = 0, zero flag set")
            .a(0x42)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(true)
            .expect_h(false)
            .expect_c(false),
            
        // SUB B (0x90)
        // Half-borrow: set when (A & 0xF) < (B & 0xF), i.e., borrow from bit 4
        OpcodeTestCase::new(0x90, "SUB B: with half-borrow")
            .description("0x10 - 0x05 = 0x0B, half-borrow because 0 < 5")
            .a(0x10)
            .b(0x05)
            .expect_a(0x0B)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true)   // 0 - 5 borrows from upper nibble
            .expect_c(false),
            
        OpcodeTestCase::new(0x90, "SUB B: no half-borrow")
            .description("0x18 - 0x05 = 0x13, no half-borrow because 8 >= 5")
            .a(0x18)
            .b(0x05)
            .expect_a(0x13)
            .expect_z(false)
            .expect_n(true)
            .expect_h(false)  // 8 - 5 = 3, no borrow needed
            .expect_c(false),
            
        OpcodeTestCase::new(0x90, "SUB B: half-borrow at boundary")
            .description("0x10 - 0x01 = 0x0F, half-borrow")
            .a(0x10)
            .b(0x01)
            .expect_a(0x0F)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true)
            .expect_c(false),
            
        OpcodeTestCase::new(0x90, "SUB B: borrow")
            .description("0x00 - 0x01 = 0xFF, borrow")
            .a(0x00)
            .b(0x01)
            .expect_a(0xFF)
            .expect_z(false)
            .expect_n(true)
            .expect_h(true)
            .expect_c(true),
            
        OpcodeTestCase::new(0x90, "SUB B: result zero")
            .description("0x10 - 0x10 = 0x00, zero flag")
            .a(0x10)
            .b(0x10)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(true)
            .expect_h(false)
            .expect_c(false),
    ]
}

// =============================================================================
// AND r - Logical AND with A
// Flags: Z 0 1 0
// =============================================================================

fn and_tests() -> Vec<OpcodeTestCase> {
    vec![
        // AND A (0xA7) - A & A = A
        OpcodeTestCase::new(0xA7, "AND A: self-AND")
            .description("A & A = A")
            .a(0x42)
            .expect_a(0x42)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
            
        OpcodeTestCase::new(0xA7, "AND A: zero")
            .description("0 & 0 = 0, zero flag")
            .a(0x00)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
            
        // AND B (0xA0)
        OpcodeTestCase::new(0xA0, "AND B: normal AND")
            .description("0xFF & 0x0F = 0x0F")
            .a(0xFF)
            .b(0x0F)
            .expect_a(0x0F)
            .expect_z(false)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
            
        OpcodeTestCase::new(0xA0, "AND B: result zero")
            .description("0xF0 & 0x0F = 0x00, zero flag")
            .a(0xF0)
            .b(0x0F)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(true)
            .expect_c(false),
    ]
}

// =============================================================================
// OR r - Logical OR with A
// Flags: Z 0 0 0
// =============================================================================

fn or_tests() -> Vec<OpcodeTestCase> {
    vec![
        // OR A (0xB7) - A | A = A
        OpcodeTestCase::new(0xB7, "OR A: self-OR")
            .description("A | A = A")
            .a(0x42)
            .expect_a(0x42)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0xB7, "OR A: zero")
            .description("0 | 0 = 0, zero flag")
            .a(0x00)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        // OR B (0xB0)
        OpcodeTestCase::new(0xB0, "OR B: normal OR")
            .description("0xF0 | 0x0F = 0xFF")
            .a(0xF0)
            .b(0x0F)
            .expect_a(0xFF)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
    ]
}

// =============================================================================
// XOR r - Logical XOR with A
// Flags: Z 0 0 0
// =============================================================================

fn xor_tests() -> Vec<OpcodeTestCase> {
    vec![
        // XOR A (0xAF) - A ^ A = 0 (common way to zero A)
        OpcodeTestCase::new(0xAF, "XOR A: self-XOR is zero")
            .description("A ^ A = 0, zero flag set")
            .a(0x42)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        // XOR B (0xA8)
        OpcodeTestCase::new(0xA8, "XOR B: normal XOR")
            .description("0xFF ^ 0x0F = 0xF0")
            .a(0xFF)
            .b(0x0F)
            .expect_a(0xF0)
            .expect_z(false)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0xA8, "XOR B: same value")
            .description("0x42 ^ 0x42 = 0x00, zero flag")
            .a(0x42)
            .b(0x42)
            .expect_a(0x00)
            .expect_z(true)
            .expect_n(false)
            .expect_h(false)
            .expect_c(false),
    ]
}

// =============================================================================
// CP r - Compare A with register (A - r, discard result)
// Flags: Z 1 H C
// =============================================================================

fn cp_tests() -> Vec<OpcodeTestCase> {
    vec![
        // CP A (0xBF) - A - A = 0, always zero
        OpcodeTestCase::new(0xBF, "CP A: self-compare")
            .description("A - A = 0, zero flag set, A unchanged")
            .a(0x42)
            .expect_a(0x42)  // A should NOT change
            .expect_z(true)
            .expect_n(true)
            .expect_h(false)
            .expect_c(false),
            
        // CP B (0xB8)
        OpcodeTestCase::new(0xB8, "CP B: A > B")
            .description("0x42 - 0x10, no flags except N")
            .a(0x42)
            .b(0x10)
            .expect_a(0x42)  // A unchanged
            .expect_z(false)
            .expect_n(true)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0xB8, "CP B: A == B")
            .description("0x42 - 0x42 = 0, zero flag")
            .a(0x42)
            .b(0x42)
            .expect_a(0x42)  // A unchanged
            .expect_z(true)
            .expect_n(true)
            .expect_h(false)
            .expect_c(false),
            
        OpcodeTestCase::new(0xB8, "CP B: A < B")
            .description("0x10 - 0x42, carry flag (borrow)")
            .a(0x10)
            .b(0x42)
            .expect_a(0x10)  // A unchanged
            .expect_z(false)
            .expect_n(true)
            .expect_h(true)
            .expect_c(true),
    ]
}
