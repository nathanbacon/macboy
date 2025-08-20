// Suggested improvements for CPU macro usage

// 1. Create a unified operand access macro
macro_rules! get_operand {
    ($cpu:expr, $reg:ident) => {
        $cpu.registers.$reg
    };
    ($cpu:expr, (HL)) => {{
        let address = wide!($cpu.registers, h, l);
        $cpu.read_mem(address)
    }};
    ($cpu:expr, u8) => {{
        let value = $cpu.read_mem($cpu.registers.pc);
        $cpu.registers.pc += 1;
        value
    }};
    ($cpu:expr, u16) => {{
        let value = $cpu.read_mem_16($cpu.registers.pc);
        $cpu.registers.pc += 2;
        value
    }};
    ($cpu:expr, i8) => {{
        let value = $cpu.read_mem($cpu.registers.pc) as i8;
        $cpu.registers.pc += 1;
        value
    }};
}

// 2. Create a unified operand store macro
macro_rules! set_operand {
    ($cpu:expr, $reg:ident, $value:expr) => {
        $cpu.registers.$reg = $value;
    };
    ($cpu:expr, (HL), $value:expr) => {{
        let address = wide!($cpu.registers, h, l);
        $cpu.write_mem(address, $value);
    }};
}

// 3. Create a flag setting macro
macro_rules! set_flags {
    ($cpu:expr, z: $z:expr, n: $n:expr, h: $h:expr, c: $c:expr) => {
        $cpu.registers.zero($z);
        $cpu.registers.negative($n);
        $cpu.registers.half_carry($h);
        $cpu.registers.carry($c);
    };
    ($cpu:expr, z: $z:expr, n: $n:expr, h: $h:expr) => {
        $cpu.registers.zero($z);
        $cpu.registers.negative($n);
        $cpu.registers.half_carry($h);
    };
}

// 4. Simplified arithmetic operations macro
macro_rules! alu_op {
    (ADD, $cpu:expr, $dest:tt, $src:tt) => {
        {
            let dest_val = get_operand!($cpu, $dest);
            let src_val = get_operand!($cpu, $src);
            let (res, carry, half_carry) = add_8_flags(dest_val, src_val);
            set_flags!($cpu, z: res == 0, n: false, h: half_carry, c: carry);
            set_operand!($cpu, $dest, res);
        }
    };
    (SUB, $cpu:expr, $dest:tt, $src:tt) => {
        {
            let dest_val = get_operand!($cpu, $dest);
            let src_val = get_operand!($cpu, $src);
            let (res, carry, half_carry) = sub_8_flags(dest_val, src_val);
            set_flags!($cpu, z: res == 0, n: true, h: half_carry, c: carry);
            set_operand!($cpu, $dest, res);
        }
    };
    (AND, $cpu:expr, $dest:tt, $src:tt) => {
        {
            let dest_val = get_operand!($cpu, $dest);
            let src_val = get_operand!($cpu, $src);
            let res = dest_val & src_val;
            set_flags!($cpu, z: res == 0, n: false, h: true, c: false);
            set_operand!($cpu, $dest, res);
        }
    };
    (OR, $cpu:expr, $dest:tt, $src:tt) => {
        {
            let dest_val = get_operand!($cpu, $dest);
            let src_val = get_operand!($cpu, $src);
            let res = dest_val | src_val;
            set_flags!($cpu, z: res == 0, n: false, h: false, c: false);
            set_operand!($cpu, $dest, res);
        }
    };
    (XOR, $cpu:expr, $dest:tt, $src:tt) => {
        {
            let dest_val = get_operand!($cpu, $dest);
            let src_val = get_operand!($cpu, $src);
            let res = dest_val ^ src_val;
            set_flags!($cpu, z: res == 0, n: false, h: false, c: false);
            set_operand!($cpu, $dest, res);
        }
    };
}

// 5. Simplified bit operations macro
macro_rules! bit_op {
    (BIT, $cpu:expr, $bit:expr, $operand:tt) => {
        {
            let value = get_operand!($cpu, $operand);
            let test_bit = 0x01 << ($bit as u8);
            let is_set = (value & test_bit) == test_bit;
            set_flags!($cpu, z: !is_set, n: false, h: true);
        }
    };
    (SET, $cpu:expr, $bit:expr, $operand:tt) => {
        {
            let mut value = get_operand!($cpu, $operand);
            value |= 0x01 << ($bit as u8);
            set_operand!($cpu, $operand, value);
        }
    };
    (RES, $cpu:expr, $bit:expr, $operand:tt) => {
        {
            let mut value = get_operand!($cpu, $operand);
            let mask = !(0x01 << ($bit as u8));
            value &= mask;
            set_operand!($cpu, $operand, value);
        }
    };
}

// 6. Rotation operations macro
macro_rules! rotate_op {
    (RLC, $cpu:expr, $operand:tt) => {
        {
            let mut value = get_operand!($cpu, $operand) as u16;
            value <<= 1;
            let carry_bit = value >> 8;
            value |= carry_bit;
            let result = value as u8;
            set_flags!($cpu, z: result == 0, n: false, h: false, c: carry_bit == 0x01);
            set_operand!($cpu, $operand, result);
        }
    };
    (RRC, $cpu:expr, $operand:tt) => {
        {
            let mut value = get_operand!($cpu, $operand);
            let carry_bit = value & 0x01;
            value >>= 1;
            value |= carry_bit << 7;
            set_flags!($cpu, z: value == 0, n: false, h: false, c: carry_bit == 0x01);
            set_operand!($cpu, $operand, value);
        }
    };
    // Add RL, RR, SLA, SRA, SRL similarly...
}

// 7. Simplified instruction macro using the above
macro_rules! instruction {
    (ADD $dest:tt, $src:tt) => {
        fn eval<T>(cpu: &mut CPU<T>)
        where
            T: MBC,
        {
            alu_op!(ADD, cpu, $dest, $src);
        }
        eval
    };
    (SUB $dest:tt, $src:tt) => {
        fn eval<T>(cpu: &mut CPU<T>)
        where
            T: MBC,
        {
            alu_op!(SUB, cpu, $dest, $src);
        }
        eval
    };
    (BIT $bit:expr, $operand:tt) => {
        fn eval<T>(cpu: &mut CPU<T>)
        where
            T: MBC,
        {
            bit_op!(BIT, cpu, $bit, $operand);
        }
        eval
    };
    (RLC $operand:tt) => {
        fn eval<T>(cpu: &mut CPU<T>)
        where
            T: MBC,
        {
            rotate_op!(RLC, cpu, $operand);
        }
        eval
    }; // ... other instructions
}

// 8. Register pair macro improvements
macro_rules! reg_pair {
    ($cpu:expr, BC) => {
        wide!($cpu.registers, b, c)
    };
    ($cpu:expr, DE) => {
        wide!($cpu.registers, d, e)
    };
    ($cpu:expr, HL) => {
        wide!($cpu.registers, h, l)
    };
    ($cpu:expr, SP) => {
        wide!($cpu.registers, s, p)
    };
    ($cpu:expr, AF) => {
        wide!($cpu.registers, a, f)
    };
}

macro_rules! set_reg_pair {
    ($cpu:expr, BC, $value:expr) => {
        wide!($cpu.registers, b, c, $value, $cpu)
    };
    ($cpu:expr, DE, $value:expr) => {
        wide!($cpu.registers, d, e, $value, $cpu)
    };
    ($cpu:expr, HL, $value:expr) => {
        wide!($cpu.registers, h, l, $value, $cpu)
    };
    ($cpu:expr, SP, $value:expr) => {
        wide!($cpu.registers, s, p, $value, $cpu)
    };
    ($cpu:expr, AF, $value:expr) => {
        wide!($cpu.registers, a, f, $value, $cpu)
    };
}

// Example of how this simplifies instruction creation:
// Instead of 24 separate ADD implementations, you'd have:
/*
vec![
    instruction!(ADD a, b),
    instruction!(ADD a, c),
    instruction!(ADD a, d),
    instruction!(ADD a, e),
    instruction!(ADD a, h),
    instruction!(ADD a, l),
    instruction!(ADD a, (HL)),
    instruction!(ADD a, a),
    // etc...
]
*/
