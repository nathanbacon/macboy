// Automatic instruction table generation

macro_rules! generate_register_ops {
    ($op:ident, $dest:ident) => {
        [
            instruction!($op $dest, b),
            instruction!($op $dest, c),
            instruction!($op $dest, d),
            instruction!($op $dest, e),
            instruction!($op $dest, h),
            instruction!($op $dest, l),
            instruction!($op $dest, (HL)),
            instruction!($op $dest, a),
        ]
    };
}

macro_rules! generate_bit_ops {
    ($op:ident, $bit:expr) => {
        [
            instruction!($op $bit, b),
            instruction!($op $bit, c),
            instruction!($op $bit, d),
            instruction!($op $bit, e),
            instruction!($op $bit, h),
            instruction!($op $bit, l),
            instruction!($op $bit, (HL)),
            instruction!($op $bit, a),
        ]
    };
}

// Usage example:
pub fn build_optimized_table() -> Vec<fn(&mut CPU<T>)> {
    let mut table = Vec::with_capacity(256);

    // Add all 8-bit ALU operations automatically
    table.extend_from_slice(&generate_register_ops!(ADD, a));
    table.extend_from_slice(&generate_register_ops!(ADC, a));
    table.extend_from_slice(&generate_register_ops!(SUB, a));
    table.extend_from_slice(&generate_register_ops!(SBC, a));
    table.extend_from_slice(&generate_register_ops!(AND, a));
    table.extend_from_slice(&generate_register_ops!(XOR, a));
    table.extend_from_slice(&generate_register_ops!(OR, a));
    table.extend_from_slice(&generate_register_ops!(CP, a));

    // Add all bit operations automatically
    for bit in 0..8 {
        table.extend_from_slice(&generate_bit_ops!(BIT, bit));
        table.extend_from_slice(&generate_bit_ops!(SET, bit));
        table.extend_from_slice(&generate_bit_ops!(RES, bit));
    }

    table
}
