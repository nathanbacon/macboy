//! Opcode Runner - Executes each GameBoy opcode and outputs JSON results
//!
//! This binary supports multiple test cases per opcode, each with:
//! - Custom setup state (registers, flags, memory)
//! - Expected outcomes (flags, register values)
//! - Descriptive test names for easy identification
//!
//! Output is JSON that can be consumed by the HTML report viewer,
//! which allows drilling down into individual test results per opcode.

use macboy_core::{cpu::CPU, gpu::VRAM, mmu::MMU};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};

mod test_definitions;
use test_definitions::get_all_tests;

/// Flag state snapshot
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FlagState {
    pub z: bool,
    pub n: bool,
    pub h: bool,
    pub c: bool,
}

impl FlagState {
    fn from_cpu(cpu: &CPU) -> Self {
        FlagState {
            z: cpu.registers.get_zero(),
            n: cpu.registers.get_negative(),
            h: cpu.registers.get_half_carry(),
            c: cpu.registers.get_carry(),
        }
    }
}

/// Expected flag value - can be specific or "don't care"
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FlagExpectation {
    Set,
    Clear,
    Unchanged,  // Don't verify this flag
}

/// Expected flags after execution
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExpectedFlags {
    pub z: Option<FlagExpectation>,
    pub n: Option<FlagExpectation>,
    pub h: Option<FlagExpectation>,
    pub c: Option<FlagExpectation>,
}

/// Setup state for a test
#[derive(Debug, Clone, Default)]
pub struct TestSetup {
    pub a: Option<u8>,
    pub b: Option<u8>,
    pub c: Option<u8>,
    pub d: Option<u8>,
    pub e: Option<u8>,
    pub h: Option<u8>,
    pub l: Option<u8>,
    pub sp: Option<u16>,
    pub flags: Option<FlagState>,
    pub memory: Vec<(u16, u8)>,  // (address, value) pairs
}

/// A single test case for an opcode
#[derive(Debug, Clone)]
pub struct OpcodeTestCase {
    pub name: String,
    pub description: String,
    pub opcode: u8,
    pub is_cb: bool,
    pub setup: TestSetup,
    pub expected_flags: ExpectedFlags,
    pub expected_a: Option<u8>,
    pub expected_cycles: Option<u64>,
}

impl OpcodeTestCase {
    pub fn new(opcode: u8, name: &str) -> Self {
        Self {
            name: name.to_string(),
            description: String::new(),
            opcode,
            is_cb: false,
            setup: TestSetup::default(),
            expected_flags: ExpectedFlags::default(),
            expected_a: None,
            expected_cycles: None,
        }
    }
    
    pub fn cb(opcode: u8, name: &str) -> Self {
        Self {
            name: name.to_string(),
            description: String::new(),
            opcode,
            is_cb: true,
            setup: TestSetup::default(),
            expected_flags: ExpectedFlags::default(),
            expected_a: None,
            expected_cycles: None,
        }
    }
    
    pub fn description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }
    
    pub fn a(mut self, val: u8) -> Self {
        self.setup.a = Some(val);
        self
    }
    
    pub fn b(mut self, val: u8) -> Self {
        self.setup.b = Some(val);
        self
    }
    
    pub fn c(mut self, val: u8) -> Self {
        self.setup.c = Some(val);
        self
    }
    
    pub fn d(mut self, val: u8) -> Self {
        self.setup.d = Some(val);
        self
    }
    
    pub fn e(mut self, val: u8) -> Self {
        self.setup.e = Some(val);
        self
    }
    
    pub fn h(mut self, val: u8) -> Self {
        self.setup.h = Some(val);
        self
    }
    
    pub fn l(mut self, val: u8) -> Self {
        self.setup.l = Some(val);
        self
    }
    
    pub fn sp(mut self, val: u16) -> Self {
        self.setup.sp = Some(val);
        self
    }
    
    pub fn flags(mut self, z: bool, n: bool, h: bool, c: bool) -> Self {
        self.setup.flags = Some(FlagState { z, n, h, c });
        self
    }
    
    pub fn memory(mut self, addr: u16, val: u8) -> Self {
        self.setup.memory.push((addr, val));
        self
    }
    
    pub fn expect_z(mut self, set: bool) -> Self {
        self.expected_flags.z = Some(if set { FlagExpectation::Set } else { FlagExpectation::Clear });
        self
    }
    
    pub fn expect_n(mut self, set: bool) -> Self {
        self.expected_flags.n = Some(if set { FlagExpectation::Set } else { FlagExpectation::Clear });
        self
    }
    
    pub fn expect_h(mut self, set: bool) -> Self {
        self.expected_flags.h = Some(if set { FlagExpectation::Set } else { FlagExpectation::Clear });
        self
    }
    
    pub fn expect_c(mut self, set: bool) -> Self {
        self.expected_flags.c = Some(if set { FlagExpectation::Set } else { FlagExpectation::Clear });
        self
    }
    
    pub fn expect_a(mut self, val: u8) -> Self {
        self.expected_a = Some(val);
        self
    }
    
    pub fn expect_cycles(mut self, cycles: u64) -> Self {
        self.expected_cycles = Some(cycles);
        self
    }
}

/// Result of a single test case
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCaseResult {
    pub name: String,
    pub description: String,
    pub passed: bool,
    pub error: Option<String>,
    pub flags_before: FlagState,
    pub flags_after: FlagState,
    pub expected_flags: HashMap<String, String>,  // Serialized expectations
    pub flag_mismatches: Vec<String>,
    pub cycles: u64,
    pub register_mismatches: Vec<String>,
}

/// Result of running all tests for a single opcode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpcodeResult {
    pub opcode: String,
    pub mnemonic: String,
    pub operands: String,
    pub all_passed: bool,
    pub tests_passed: usize,
    pub tests_failed: usize,
    pub test_results: Vec<TestCaseResult>,
    // Legacy fields for basic execution (when no specific tests defined)
    pub basic_execution_success: bool,
    pub basic_execution_error: Option<String>,
}

/// Full report structure
#[derive(Debug, Serialize, Deserialize)]
pub struct OpcodeReport {
    pub timestamp: String,
    pub unprefixed: HashMap<String, OpcodeResult>,
    pub cbprefixed: HashMap<String, OpcodeResult>,
    pub summary: ReportSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReportSummary {
    pub unprefixed_total: usize,
    pub unprefixed_success: usize,
    pub unprefixed_failed: usize,
    pub unprefixed_skipped: usize,
    pub unprefixed_tests_total: usize,
    pub unprefixed_tests_passed: usize,
    pub cb_total: usize,
    pub cb_success: usize,
    pub cb_failed: usize,
    pub cb_skipped: usize,
    pub cb_tests_total: usize,
    pub cb_tests_passed: usize,
}

/// Create a fresh CPU for testing
fn setup_cpu() -> CPU<'static> {
    let gpu = Box::leak(Box::new(VRAM::new()));
    let mmu = Box::leak(Box::new(MMU::new_with_mbc3(gpu)));
    CPU::new(mmu)
}

/// Opcodes to skip (illegal, halt, stop, etc.)
fn should_skip(opcode: u8, is_cb: bool) -> Option<&'static str> {
    if !is_cb {
        match opcode {
            0xD3 | 0xDB | 0xDD | 0xE3 | 0xE4 | 0xEB | 0xEC | 0xED | 0xF4 | 0xFC | 0xFD => {
                Some("ILLEGAL")
            }
            0x10 => Some("STOP"),
            0x76 => Some("HALT"),
            0xCB => Some("PREFIX"),
            _ => None,
        }
    } else {
        None // All CB opcodes are valid
    }
}

/// Get mnemonic and operands for an opcode (simplified, will be enhanced by JSON)
fn get_opcode_info(opcode: u8, is_cb: bool) -> (String, String) {
    if is_cb {
        let op_type = (opcode >> 6) & 0x03;
        let bit = (opcode >> 3) & 0x07;
        let reg = opcode & 0x07;
        let reg_name = match reg {
            0 => "B", 1 => "C", 2 => "D", 3 => "E",
            4 => "H", 5 => "L", 6 => "(HL)", 7 => "A",
            _ => "?"
        };
        
        let (mnemonic, operands) = match op_type {
            0 => {
                let mn = match (opcode >> 3) & 0x07 {
                    0 => "RLC", 1 => "RRC", 2 => "RL", 3 => "RR",
                    4 => "SLA", 5 => "SRA", 6 => "SWAP", 7 => "SRL",
                    _ => "?"
                };
                (mn.to_string(), reg_name.to_string())
            }
            1 => ("BIT".to_string(), format!("{}, {}", bit, reg_name)),
            2 => ("RES".to_string(), format!("{}, {}", bit, reg_name)),
            3 => ("SET".to_string(), format!("{}, {}", bit, reg_name)),
            _ => ("?".to_string(), "?".to_string())
        };
        (mnemonic, operands)
    } else {
        // Simplified unprefixed mnemonics
        (format!("OP_{:02X}", opcode), String::new())
    }
}

/// Set up CPU with default state for basic execution test
fn setup_cpu_default(cpu: &mut CPU, opcode: u8, is_cb: bool) {
    cpu.registers.pc = 0xA000;
    
    if is_cb {
        cpu.mmu.write(0xA000, 0xCB);
        cpu.mmu.write(0xA001, opcode);
    } else {
        cpu.mmu.write(0xA000, opcode);
        cpu.mmu.write(0xA001, 0x00);
        cpu.mmu.write(0xA002, 0x00);
        cpu.mmu.write(0xA003, 0x00);
    }
    
    // Use working RAM (0xDFFE) for stack - same as opcode_tests.rs
    cpu.registers.s = 0xDF;
    cpu.registers.p = 0xFE;
    // Pre-populate return address on stack for RET instructions
    cpu.mmu.write(0xDFFE, 0x00);
    cpu.mmu.write(0xDFFF, 0xA1);
    
    cpu.registers.a = 0x42;
    cpu.registers.b = 0x11;
    cpu.registers.c = 0x00;  // Use 0x00 so LD (FF00+C),A writes to 0xFF00 (P1, which is handled)
    cpu.registers.d = 0x33;
    cpu.registers.e = 0x44;
    cpu.registers.h = 0xA0;
    cpu.registers.l = 0x80;
    
    let hl = ((cpu.registers.h as u16) << 8) | (cpu.registers.l as u16);
    cpu.mmu.write(hl, 0x55);
    
    cpu.registers.f = 0x00;
}

/// Set up CPU with custom test case state
fn setup_cpu_for_test(cpu: &mut CPU, test: &OpcodeTestCase) {
    cpu.registers.pc = 0xA000;
    
    if test.is_cb {
        cpu.mmu.write(0xA000, 0xCB);
        cpu.mmu.write(0xA001, test.opcode);
    } else {
        cpu.mmu.write(0xA000, test.opcode);
        cpu.mmu.write(0xA001, 0x00);
        cpu.mmu.write(0xA002, 0x00);
        cpu.mmu.write(0xA003, 0x00);
    }
    
    // Set SP - use working RAM (0xDFFE) like opcode_tests.rs
    let sp = test.setup.sp.unwrap_or(0xDFFE);
    cpu.registers.s = (sp >> 8) as u8;
    cpu.registers.p = (sp & 0xFF) as u8;
    // Pre-populate return address on stack for RET instructions
    cpu.mmu.write(0xDFFE, 0x00);
    cpu.mmu.write(0xDFFF, 0xA1);
    
    // Set registers with test values or defaults
    cpu.registers.a = test.setup.a.unwrap_or(0x00);
    cpu.registers.b = test.setup.b.unwrap_or(0x00);
    cpu.registers.c = test.setup.c.unwrap_or(0x00);
    cpu.registers.d = test.setup.d.unwrap_or(0x00);
    cpu.registers.e = test.setup.e.unwrap_or(0x00);
    cpu.registers.h = test.setup.h.unwrap_or(0xA0);
    cpu.registers.l = test.setup.l.unwrap_or(0x80);
    
    // Set up (HL) memory location
    let hl = ((cpu.registers.h as u16) << 8) | (cpu.registers.l as u16);
    cpu.mmu.write(hl, 0x00);
    
    // Set flags
    if let Some(ref flags) = test.setup.flags {
        cpu.registers.f = 0;
        if flags.z { cpu.registers.zero(true); }
        if flags.n { cpu.registers.negative(true); }
        if flags.h { cpu.registers.half_carry(true); }
        if flags.c { cpu.registers.carry(true); }
    } else {
        cpu.registers.f = 0x00;
    }
    
    // Set up custom memory locations
    for (addr, val) in &test.setup.memory {
        cpu.mmu.write(*addr, *val);
    }
}

/// Run a single test case and verify expectations
fn run_test_case(test: &OpcodeTestCase) -> TestCaseResult {
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut cpu = setup_cpu();
        setup_cpu_for_test(&mut cpu, test);
        
        let flags_before = FlagState::from_cpu(&cpu);
        let cycles = cpu.exec_next_instruction();
        let flags_after = FlagState::from_cpu(&cpu);
        let a_after = cpu.registers.a;
        
        (flags_before, flags_after, cycles, a_after)
    }));
    
    match result {
        Ok((flags_before, flags_after, cycles, a_after)) => {
            let mut flag_mismatches = Vec::new();
            let mut expected_flags_map = HashMap::new();
            
            // Check Z flag
            if let Some(ref exp) = test.expected_flags.z {
                let exp_str = match exp {
                    FlagExpectation::Set => "1",
                    FlagExpectation::Clear => "0",
                    FlagExpectation::Unchanged => "-",
                };
                expected_flags_map.insert("z".to_string(), exp_str.to_string());
                
                match exp {
                    FlagExpectation::Set if !flags_after.z => {
                        flag_mismatches.push(format!("Z: expected SET, got CLEAR"));
                    }
                    FlagExpectation::Clear if flags_after.z => {
                        flag_mismatches.push(format!("Z: expected CLEAR, got SET"));
                    }
                    _ => {}
                }
            }
            
            // Check N flag
            if let Some(ref exp) = test.expected_flags.n {
                let exp_str = match exp {
                    FlagExpectation::Set => "1",
                    FlagExpectation::Clear => "0",
                    FlagExpectation::Unchanged => "-",
                };
                expected_flags_map.insert("n".to_string(), exp_str.to_string());
                
                match exp {
                    FlagExpectation::Set if !flags_after.n => {
                        flag_mismatches.push(format!("N: expected SET, got CLEAR"));
                    }
                    FlagExpectation::Clear if flags_after.n => {
                        flag_mismatches.push(format!("N: expected CLEAR, got SET"));
                    }
                    _ => {}
                }
            }
            
            // Check H flag
            if let Some(ref exp) = test.expected_flags.h {
                let exp_str = match exp {
                    FlagExpectation::Set => "1",
                    FlagExpectation::Clear => "0",
                    FlagExpectation::Unchanged => "-",
                };
                expected_flags_map.insert("h".to_string(), exp_str.to_string());
                
                match exp {
                    FlagExpectation::Set if !flags_after.h => {
                        flag_mismatches.push(format!("H: expected SET, got CLEAR"));
                    }
                    FlagExpectation::Clear if flags_after.h => {
                        flag_mismatches.push(format!("H: expected CLEAR, got SET"));
                    }
                    _ => {}
                }
            }
            
            // Check C flag
            if let Some(ref exp) = test.expected_flags.c {
                let exp_str = match exp {
                    FlagExpectation::Set => "1",
                    FlagExpectation::Clear => "0",
                    FlagExpectation::Unchanged => "-",
                };
                expected_flags_map.insert("c".to_string(), exp_str.to_string());
                
                match exp {
                    FlagExpectation::Set if !flags_after.c => {
                        flag_mismatches.push(format!("C: expected SET, got CLEAR"));
                    }
                    FlagExpectation::Clear if flags_after.c => {
                        flag_mismatches.push(format!("C: expected CLEAR, got SET"));
                    }
                    _ => {}
                }
            }
            
            // Check register values
            let mut register_mismatches = Vec::new();
            if let Some(expected_a) = test.expected_a {
                if a_after != expected_a {
                    register_mismatches.push(format!("A: expected 0x{:02X}, got 0x{:02X}", expected_a, a_after));
                }
            }
            
            // Check cycles
            if let Some(expected_cycles) = test.expected_cycles {
                if cycles != expected_cycles {
                    register_mismatches.push(format!("Cycles: expected {}, got {}", expected_cycles, cycles));
                }
            }
            
            let passed = flag_mismatches.is_empty() && register_mismatches.is_empty();
            
            TestCaseResult {
                name: test.name.clone(),
                description: test.description.clone(),
                passed,
                error: None,
                flags_before,
                flags_after,
                expected_flags: expected_flags_map,
                flag_mismatches,
                cycles,
                register_mismatches,
            }
        }
        Err(e) => {
            let error_msg = if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic".to_string()
            };
            
            TestCaseResult {
                name: test.name.clone(),
                description: test.description.clone(),
                passed: false,
                error: Some(error_msg),
                flags_before: FlagState { z: false, n: false, h: false, c: false },
                flags_after: FlagState { z: false, n: false, h: false, c: false },
                expected_flags: HashMap::new(),
                flag_mismatches: Vec::new(),
                cycles: 0,
                register_mismatches: Vec::new(),
            }
        }
    }
}

/// Run basic execution test (just checks if opcode executes without panic)
fn run_basic_execution(opcode: u8, is_cb: bool) -> (bool, Option<String>, FlagState, FlagState, u64) {
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut cpu = setup_cpu();
        setup_cpu_default(&mut cpu, opcode, is_cb);
        
        let flags_before = FlagState::from_cpu(&cpu);
        let cycles = cpu.exec_next_instruction();
        let flags_after = FlagState::from_cpu(&cpu);
        
        (flags_before, flags_after, cycles)
    }));
    
    match result {
        Ok((flags_before, flags_after, cycles)) => {
            (true, None, flags_before, flags_after, cycles)
        }
        Err(e) => {
            let error_msg = if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic".to_string()
            };
            (false, Some(error_msg), 
             FlagState { z: false, n: false, h: false, c: false },
             FlagState { z: false, n: false, h: false, c: false },
             0)
        }
    }
}

/// Run all tests for a single opcode
fn run_opcode_tests(opcode: u8, is_cb: bool, tests: &[OpcodeTestCase]) -> OpcodeResult {
    let opcode_str = format!("0x{:02X}", opcode);
    let (mnemonic, operands) = get_opcode_info(opcode, is_cb);
    
    // Check if we should skip this opcode
    if let Some(reason) = should_skip(opcode, is_cb) {
        return OpcodeResult {
            opcode: opcode_str,
            mnemonic: reason.to_string(),
            operands,
            all_passed: true,
            tests_passed: 0,
            tests_failed: 0,
            test_results: Vec::new(),
            basic_execution_success: true,
            basic_execution_error: Some(format!("Skipped: {}", reason)),
        };
    }
    
    // Run basic execution test
    let (basic_success, basic_error, _, _, _) = run_basic_execution(opcode, is_cb);
    
    // Run specific test cases for this opcode
    let mut test_results = Vec::new();
    let mut tests_passed = 0;
    let mut tests_failed = 0;
    
    for test in tests {
        let result = run_test_case(test);
        if result.passed {
            tests_passed += 1;
        } else {
            tests_failed += 1;
        }
        test_results.push(result);
    }
    
    // Overall pass/fail: basic execution must succeed AND all tests must pass
    let all_passed = basic_success && tests_failed == 0;
    
    OpcodeResult {
        opcode: opcode_str,
        mnemonic,
        operands,
        all_passed,
        tests_passed,
        tests_failed,
        test_results,
        basic_execution_success: basic_success,
        basic_execution_error: basic_error,
    }
}

fn main() {
    eprintln!("Running all opcodes with test cases...\n");
    
    // Get all defined tests grouped by opcode
    let all_tests = get_all_tests();
    
    let mut unprefixed = HashMap::new();
    let mut cbprefixed = HashMap::new();
    
    let mut unprefixed_success = 0;
    let mut unprefixed_failed = 0;
    let mut unprefixed_skipped = 0;
    let mut unprefixed_tests_total = 0;
    let mut unprefixed_tests_passed = 0;
    
    let mut cb_success = 0;
    let mut cb_failed = 0;
    let mut cb_skipped = 0;
    let mut cb_tests_total = 0;
    let mut cb_tests_passed = 0;
    
    // Run all unprefixed opcodes
    for opcode in 0x00u8..=0xFF {
        let key = format!("0x{:02X}", opcode);
        let tests_for_opcode: Vec<OpcodeTestCase> = all_tests
            .iter()
            .filter(|t| !t.is_cb && t.opcode == opcode)
            .cloned()
            .collect();
        
        let result = run_opcode_tests(opcode, false, &tests_for_opcode);
        
        if result.basic_execution_error.as_ref().map(|e| e.starts_with("Skipped")).unwrap_or(false) {
            unprefixed_skipped += 1;
        } else if result.all_passed {
            unprefixed_success += 1;
        } else {
            unprefixed_failed += 1;
            eprintln!("  FAIL 0x{:02X}: exec={}, tests={}/{}", 
                     opcode, result.basic_execution_success, 
                     result.tests_passed, result.tests_passed + result.tests_failed);
            for tr in &result.test_results {
                if !tr.passed {
                    eprintln!("    - {}: {:?}", tr.name, tr.flag_mismatches);
                }
            }
        }
        
        unprefixed_tests_total += result.test_results.len();
        unprefixed_tests_passed += result.tests_passed;
        
        unprefixed.insert(key, result);
    }
    
    // Run all CB-prefixed opcodes
    for opcode in 0x00u8..=0xFF {
        let key = format!("0x{:02X}", opcode);
        let tests_for_opcode: Vec<OpcodeTestCase> = all_tests
            .iter()
            .filter(|t| t.is_cb && t.opcode == opcode)
            .cloned()
            .collect();
        
        let result = run_opcode_tests(opcode, true, &tests_for_opcode);
        
        if result.basic_execution_error.as_ref().map(|e| e.starts_with("Skipped")).unwrap_or(false) {
            cb_skipped += 1;
        } else if result.all_passed {
            cb_success += 1;
        } else {
            cb_failed += 1;
            eprintln!("  FAIL CB 0x{:02X}: exec={}, tests={}/{}", 
                     opcode, result.basic_execution_success,
                     result.tests_passed, result.tests_passed + result.tests_failed);
        }
        
        cb_tests_total += result.test_results.len();
        cb_tests_passed += result.tests_passed;
        
        cbprefixed.insert(key, result);
    }
    
    let report = OpcodeReport {
        timestamp: chrono_lite_timestamp(),
        unprefixed,
        cbprefixed,
        summary: ReportSummary {
            unprefixed_total: 256,
            unprefixed_success,
            unprefixed_failed,
            unprefixed_skipped,
            unprefixed_tests_total,
            unprefixed_tests_passed,
            cb_total: 256,
            cb_success,
            cb_failed,
            cb_skipped,
            cb_tests_total,
            cb_tests_passed,
        },
    };
    
    eprintln!("\nSummary:");
    eprintln!("  Unprefixed: {} success, {} failed, {} skipped", 
              unprefixed_success, unprefixed_failed, unprefixed_skipped);
    eprintln!("    Tests: {}/{} passed", unprefixed_tests_passed, unprefixed_tests_total);
    eprintln!("  CB-prefixed: {} success, {} failed, {} skipped",
              cb_success, cb_failed, cb_skipped);
    eprintln!("    Tests: {}/{} passed", cb_tests_passed, cb_tests_total);
    
    // Output JSON to stdout
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

/// Simple timestamp without external crate
fn chrono_lite_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    format!("{}", duration.as_secs())
}
