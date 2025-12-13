# GameBoy CPU Opcode Test Coverage

This document tracks which CPU opcodes have been tested in the test suite. The GameBoy CPU has 256 primary opcodes (0x00-0xFF) and 256 extended opcodes (0xCB 0x00 - 0xCB 0xFF).

## Test Status Legend

- ✅ **FULLY_TESTED** - Comprehensive tests exist covering all edge cases
- 🟡 **PARTIALLY_TESTED** - Basic test exists but may lack edge case coverage
- ❌ **NOT_TESTED** - No tests exist for this opcode
- ⚫ **INVALID** - Invalid/undefined opcode on GameBoy hardware

## Primary Opcodes (0x00-0xFF)

### 0x00-0x0F: Basic Instructions & 16-bit Loads

| Opcode | Mnemonic   | Status | Test Location                                                                                | Notes                    |
| ------ | ---------- | ------ | -------------------------------------------------------------------------------------------- | ------------------------ |
| 0x00   | NOP        | ✅     | `cpu.rs:test_timing_accuracy`, `cpu_comprehensive_tests.rs:test_system_control_instructions` | Full coverage            |
| 0x01   | LD BC,nn   | ✅     | `cpu.rs:test_ld_bc_word`, `cpu_comprehensive_tests.rs:test_immediate_load_16bit`             | Full coverage            |
| 0x02   | LD (BC),A  | ✅     | `cpu.rs:test_ld_mem_bc_a`                                                                    | Full coverage            |
| 0x03   | INC BC     | ✅     | `cpu.rs:test_word_reg_inc`, `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`      | Full coverage            |
| 0x04   | INC B      | ✅     | `cpu.rs:test_inc_b*`, `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                  | Comprehensive edge cases |
| 0x05   | DEC B      | ✅     | `cpu.rs:test_dec_b`, `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                   | Comprehensive edge cases |
| 0x06   | LD B,n     | ✅     | `cpu.rs:test_ld_b_u8`, `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`           | Full coverage            |
| 0x07   | RLCA       | ✅     | `cpu.rs:test_rlca`, `cpu_comprehensive_tests.rs:test_timing_accuracy`                        | Full coverage            |
| 0x08   | LD (nn),SP | ✅     | `cpu.rs:test_ld_u16_sp`, `cpu_comprehensive_tests.rs:test_stack_pointer_operations`          | Full coverage            |
| 0x09   | ADD HL,BC  | ✅     | `cpu.rs:test_add_hl_bc`, `cpu_comprehensive_tests.rs:test_timing_accuracy`                   | Full coverage            |
| 0x0A   | LD A,(BC)  | ✅     | `cpu.rs:test_ld_a_bc_`                                                                       | Full coverage            |
| 0x0B   | DEC BC     | ✅     | `cpu.rs:test_dec_bc`, `cpu_comprehensive_tests.rs:test_dec_rr_all_pairs`                     | Full coverage            |
| 0x0C   | INC C      | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                                        | Full coverage            |
| 0x0D   | DEC C      | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                                        | Full coverage            |
| 0x0E   | LD C,n     | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_n_all_registers`                                       | Full coverage            |
| 0x0F   | RRCA       | ✅     | `cpu.rs:test_rrca`                                                                           | Full coverage            |

### 0x10-0x1F: 16-bit Operations & Relative Jumps

| Opcode | Mnemonic  | Status | Test Location                                                          | Notes                    |
| ------ | --------- | ------ | ---------------------------------------------------------------------- | ------------------------ |
| 0x10   | STOP      | ✅     | `cpu_comprehensive_tests.rs:test_stop_instruction`                     | Full coverage            |
| 0x11   | LD DE,nn  | ✅     | `cpu_comprehensive_tests.rs:test_immediate_load_16bit`                 | Full coverage            |
| 0x12   | LD (DE),A | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                      | Basic test               |
| 0x13   | INC DE    | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`            | Full coverage            |
| 0x14   | INC D     | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                  | Full coverage            |
| 0x15   | DEC D     | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                  | Full coverage            |
| 0x16   | LD D,n    | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`            | Full coverage            |
| 0x17   | RLA       | ✅     | `cpu.rs:test_rla*`                                                     | Comprehensive edge cases |
| 0x18   | JR n      | ✅     | `cpu.rs:test_jr_i8*`, `cpu_comprehensive_tests.rs:test_relative_jumps` | Comprehensive edge cases |
| 0x19   | ADD HL,DE | ✅     | `cpu_comprehensive_tests.rs:test_16bit_arithmetic`                     | Full coverage            |
| 0x1A   | LD A,(DE) | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                      | Basic test               |
| 0x1B   | DEC DE    | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`            | Full coverage            |
| 0x1C   | INC E     | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                  | Full coverage            |
| 0x1D   | DEC E     | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                  | Full coverage            |
| 0x1E   | LD E,n    | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`            | Full coverage            |
| 0x1F   | RRA       | ✅     | `cpu.rs:test_rra`                                                      | Full coverage            |

### 0x20-0x2F: Conditional Jumps & 16-bit Operations

| Opcode | Mnemonic   | Status | Test Location                                                             | Notes                    |
| ------ | ---------- | ------ | ------------------------------------------------------------------------- | ------------------------ |
| 0x20   | JR NZ,n    | ✅     | `cpu.rs:test_jr_nz_i8*`, `cpu_comprehensive_tests.rs:test_relative_jumps` | Comprehensive edge cases |
| 0x21   | LD HL,nn   | ✅     | `cpu_comprehensive_tests.rs:test_immediate_load_16bit`                    | Full coverage            |
| 0x22   | LD (HL+),A | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                         | Basic test               |
| 0x23   | INC HL     | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`               | Full coverage            |
| 0x24   | INC H      | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                     | Full coverage            |
| 0x25   | DEC H      | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                     | Full coverage            |
| 0x26   | LD H,n     | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`               | Full coverage            |
| 0x27   | DAA        | ✅     | `cpu.rs:test_daa*`                                                        | Comprehensive edge cases |
| 0x28   | JR Z,n     | ✅     | `cpu.rs:test_jr_z_i8*`, `cpu_comprehensive_tests.rs:test_relative_jumps`  | Comprehensive edge cases |
| 0x29   | ADD HL,HL  | ✅     | `cpu_comprehensive_tests.rs:test_16bit_arithmetic`                        | Full coverage            |
| 0x2A   | LD A,(HL+) | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                         | Basic test               |
| 0x2B   | DEC HL     | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`               | Full coverage            |
| 0x2C   | INC L      | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                     | Full coverage            |
| 0x2D   | DEC L      | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                     | Full coverage            |
| 0x2E   | LD L,n     | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`               | Full coverage            |
| 0x2F   | CPL        | ✅     | `cpu.rs:test_cpl`                                                         | Full coverage            |

### 0x30-0x3F: More Conditional Jumps & Stack Operations

| Opcode | Mnemonic   | Status | Test Location                                                                                                          | Notes                    |
| ------ | ---------- | ------ | ---------------------------------------------------------------------------------------------------------------------- | ------------------------ |
| 0x30   | JR NC,n    | ✅     | `cpu_comprehensive_tests.rs:test_relative_jumps`                                                                       | Full coverage            |
| 0x31   | LD SP,nn   | ✅     | `cpu_comprehensive_tests.rs:test_immediate_load_16bit`                                                                 | Full coverage            |
| 0x32   | LD (HL-),A | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                                                                      | Basic test               |
| 0x33   | INC SP     | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`                                                            | Full coverage            |
| 0x34   | INC (HL)   | ✅     | `cpu.rs:test_inc_mem_hl`, `cpu_comprehensive_tests.rs:test_increment_decrement_memory`                                 | Comprehensive edge cases |
| 0x35   | DEC (HL)   | ✅     | `cpu_comprehensive_tests.rs:test_increment_decrement_memory`                                                           | Comprehensive edge cases |
| 0x36   | LD (HL),n  | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`                                                            | Full coverage            |
| 0x37   | SCF        | ✅     | `cpu.rs:test_scf`                                                                                                      | Full coverage            |
| 0x38   | JR C,n     | ✅     | `cpu_comprehensive_tests.rs:test_relative_jumps`                                                                       | Full coverage            |
| 0x39   | ADD HL,SP  | ✅     | `cpu_comprehensive_tests.rs:test_16bit_arithmetic`                                                                     | Full coverage            |
| 0x3A   | LD A,(HL-) | ✅     | `cpu_comprehensive_tests.rs:test_timing_accuracy`                                                                      | Basic test               |
| 0x3B   | DEC SP     | ✅     | `cpu_comprehensive_tests.rs:test_16bit_increment_decrement`                                                            | Full coverage            |
| 0x3C   | INC A      | ✅     | `cpu_comprehensive_tests.rs:test_inc_r_all_registers`                                                                  | Full coverage            |
| 0x3D   | DEC A      | ✅     | `cpu_comprehensive_tests.rs:test_dec_r_all_registers`                                                                  | Full coverage            |
| 0x3E   | LD A,n     | ✅     | `cpu_comprehensive_tests.rs:test_missing_ld_immediate_8bit`, `cpu_comprehensive_tests.rs:test_memory_addressing_modes` | Full coverage            |
| 0x3F   | CCF        | ✅     | `cpu.rs:test_ccf`                                                                                                      | Full coverage            |

### 0x40-0x4F: 8-bit Load Instructions (LD r,r) - B & C destinations

| Opcode | Mnemonic  | Status | Test Location                                                                   | Notes         |
| ------ | --------- | ------ | ------------------------------------------------------------------------------- | ------------- |
| 0x40   | LD B,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x41   | LD B,C    | ✅     | `cpu.rs:test_ld_b_c`, `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x42   | LD B,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x43   | LD B,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x44   | LD B,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x45   | LD B,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x46   | LD B,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                       | Full coverage |
| 0x47   | LD B,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x48   | LD C,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x49   | LD C,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x4A   | LD C,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x4B   | LD C,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x4C   | LD C,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x4D   | LD C,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |
| 0x4E   | LD C,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                       | Full coverage |
| 0x4F   | LD C,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                       | Full coverage |

### 0x50-0x5F: 8-bit Load Instructions (LD r,r) - D & E destinations

| Opcode | Mnemonic  | Status | Test Location                                             | Notes         |
| ------ | --------- | ------ | --------------------------------------------------------- | ------------- |
| 0x50   | LD D,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x51   | LD D,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x52   | LD D,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x53   | LD D,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x54   | LD D,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x55   | LD D,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x56   | LD D,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes` | Full coverage |
| 0x57   | LD D,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x58   | LD E,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x59   | LD E,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x5A   | LD E,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x5B   | LD E,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x5C   | LD E,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x5D   | LD E,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x5E   | LD E,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes` | Full coverage |
| 0x5F   | LD E,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |

### 0x60-0x6F: 8-bit Load Instructions (LD r,r) - H & L destinations

| Opcode | Mnemonic  | Status | Test Location                                             | Notes         |
| ------ | --------- | ------ | --------------------------------------------------------- | ------------- |
| 0x60   | LD H,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x61   | LD H,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x62   | LD H,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x63   | LD H,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x64   | LD H,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x65   | LD H,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x66   | LD H,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes` | Full coverage |
| 0x67   | LD H,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x68   | LD L,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x69   | LD L,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x6A   | LD L,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x6B   | LD L,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x6C   | LD L,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x6D   | LD L,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |
| 0x6E   | LD L,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes` | Full coverage |
| 0x6F   | LD L,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations` | Full coverage |

### 0x70-0x7F: 8-bit Store Instructions & LD A,r

| Opcode | Mnemonic  | Status | Test Location                                                                                                           | Notes         |
| ------ | --------- | ------ | ----------------------------------------------------------------------------------------------------------------------- | ------------- |
| 0x70   | LD (HL),B | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x71   | LD (HL),C | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x72   | LD (HL),D | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x73   | LD (HL),E | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x74   | LD (HL),H | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x75   | LD (HL),L | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x76   | HALT      | ✅     | `cpu_comprehensive_tests.rs:test_system_control_instructions`                                                           | Basic test    |
| 0x77   | LD (HL),A | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x78   | LD A,B    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |
| 0x79   | LD A,C    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |
| 0x7A   | LD A,D    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |
| 0x7B   | LD A,E    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`, `cpu_comprehensive_tests.rs:test_type_safe_opcode_execution` | Full coverage |
| 0x7C   | LD A,H    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |
| 0x7D   | LD A,L    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |
| 0x7E   | LD A,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_addressing_modes`                                                               | Full coverage |
| 0x7F   | LD A,A    | ✅     | `cpu_comprehensive_tests.rs:test_ld_r_r_all_combinations`                                                               | Full coverage |

### 0x80-0x8F: 8-bit Arithmetic - ADD & ADC

| Opcode | Mnemonic   | Status | Test Location                                                                                                | Notes                    |
| ------ | ---------- | ------ | ------------------------------------------------------------------------------------------------------------ | ------------------------ |
| 0x80   | ADD A,B    | ✅     | `cpu.rs:test_add_a_b*`, `cpu_comprehensive_tests.rs:test_add_a_r_*`                                          | Comprehensive edge cases |
| 0x81   | ADD A,C    | ✅     | `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`                                                      | Full coverage            |
| 0x82   | ADD A,D    | ✅     | `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`                                                      | Full coverage            |
| 0x83   | ADD A,E    | ✅     | `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`                                                      | Full coverage            |
| 0x84   | ADD A,H    | ✅     | `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`                                                      | Full coverage            |
| 0x85   | ADD A,L    | ✅     | `cpu.rs:test_add_a_l_flags*`, `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`                        | Comprehensive edge cases |
| 0x86   | ADD A,(HL) | ✅     | `cpu.rs:test_add_a_hl`                                                                                       | Full coverage            |
| 0x87   | ADD A,A    | ✅     | `cpu_comprehensive_tests.rs:test_add_a_r_comprehensive`, `cpu_comprehensive_tests.rs:test_flag_interactions` | Full coverage            |
| 0x88   | ADC A,B    | ✅     | `cpu.rs:test_adc_a_b_with_carry`, `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                | Comprehensive edge cases |
| 0x89   | ADC A,C    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |
| 0x8A   | ADC A,D    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |
| 0x8B   | ADC A,E    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |
| 0x8C   | ADC A,H    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |
| 0x8D   | ADC A,L    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |
| 0x8E   | ADC A,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_adc_a_hl_ptr`                                                               | Full coverage            |
| 0x8F   | ADC A,A    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                                                  | Full coverage            |

### 0x90-0x9F: 8-bit Arithmetic - SUB & SBC

| Opcode | Mnemonic   | Status | Test Location                                                                       | Notes                    |
| ------ | ---------- | ------ | ----------------------------------------------------------------------------------- | ------------------------ |
| 0x90   | SUB B      | ✅     | `cpu.rs:test_sub_a_b*`, `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`     | Comprehensive edge cases |
| 0x91   | SUB C      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x92   | SUB D      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x93   | SUB E      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x94   | SUB H      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x95   | SUB L      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x96   | SUB (HL)   | ✅     | `cpu_comprehensive_tests.rs:test_sub_hl_ptr`                                        | Full coverage            |
| 0x97   | SUB A      | ✅     | `cpu_comprehensive_tests.rs:test_sub_a_r_comprehensive`                             | Full coverage            |
| 0x98   | SBC A,B    | ✅     | `cpu.rs:test_sbc_a_b*`, `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants` | Comprehensive edge cases |
| 0x99   | SBC A,C    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |
| 0x9A   | SBC A,D    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |
| 0x9B   | SBC A,E    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |
| 0x9C   | SBC A,H    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |
| 0x9D   | SBC A,L    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |
| 0x9E   | SBC A,(HL) | ✅     | `cpu_comprehensive_tests.rs:test_sbc_a_hl_ptr`                                      | Full coverage            |
| 0x9F   | SBC A,A    | ✅     | `cpu_comprehensive_tests.rs:test_adc_sbc_register_variants`                         | Full coverage            |

### 0xA0-0xAF: 8-bit Logic - AND, XOR, OR

| Opcode | Mnemonic | Status | Test Location                                                                  | Notes         |
| ------ | -------- | ------ | ------------------------------------------------------------------------------ | ------------- |
| 0xA0   | AND B    | ✅     | `cpu.rs:test_and_a_b`, `cpu_comprehensive_tests.rs:test_and_register_variants` | Full coverage |
| 0xA1   | AND C    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA2   | AND D    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA3   | AND E    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA4   | AND H    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA5   | AND L    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA6   | AND (HL) | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA7   | AND A    | ✅     | `cpu_comprehensive_tests.rs:test_and_register_variants`                        | Full coverage |
| 0xA8   | XOR B    | ✅     | `cpu.rs:test_xor_a_b`, `cpu_comprehensive_tests.rs:test_xor_register_variants` | Full coverage |
| 0xA9   | XOR C    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAA   | XOR D    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAB   | XOR E    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAC   | XOR H    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAD   | XOR L    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAE   | XOR (HL) | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |
| 0xAF   | XOR A    | ✅     | `cpu_comprehensive_tests.rs:test_xor_register_variants`                        | Full coverage |

### 0xB0-0xBF: 8-bit Logic - OR & Compare

| Opcode | Mnemonic | Status | Test Location                                                                 | Notes                    |
| ------ | -------- | ------ | ----------------------------------------------------------------------------- | ------------------------ |
| 0xB0   | OR B     | ✅     | `cpu.rs:test_or_a_b`, `cpu_comprehensive_tests.rs:test_or_register_variants`  | Full coverage            |
| 0xB1   | OR C     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB2   | OR D     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB3   | OR E     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB4   | OR H     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB5   | OR L     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB6   | OR (HL)  | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB7   | OR A     | ✅     | `cpu_comprehensive_tests.rs:test_or_register_variants`                        | Full coverage            |
| 0xB8   | CP B     | ✅     | `cpu.rs:test_cp_a_b*`, `cpu_comprehensive_tests.rs:test_cp_register_variants` | Comprehensive edge cases |
| 0xB9   | CP C     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBA   | CP D     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBB   | CP E     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBC   | CP H     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBD   | CP L     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBE   | CP (HL)  | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |
| 0xBF   | CP A     | ✅     | `cpu_comprehensive_tests.rs:test_cp_register_variants`                        | Full coverage            |

### 0xC0-0xCF: Conditional Returns, Stack Ops & Immediate Arithmetic

| Opcode | Mnemonic   | Status | Test Location                                                            | Notes                   |
| ------ | ---------- | ------ | ------------------------------------------------------------------------ | ----------------------- |
| 0xC0   | RET NZ     | ✅     | `cpu_comprehensive_tests.rs:test_conditional_return_instructions`        | Full coverage           |
| 0xC1   | POP BC     | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`               | Full coverage           |
| 0xC2   | JP NZ,nn   | ✅     | `cpu_comprehensive_tests.rs:test_conditional_jump_absolute_instructions` | Full coverage           |
| 0xC3   | JP nn      | ✅     | `cpu_comprehensive_tests.rs:test_jump_absolute_instructions`             | Full coverage           |
| 0xC4   | CALL NZ,nn | ✅     | `cpu_comprehensive_tests.rs:test_conditional_call_instructions`          | Full coverage           |
| 0xC5   | PUSH BC    | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`               | Full coverage           |
| 0xC6   | ADD A,n    | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions`      | Full coverage           |
| 0xC7   | RST 00h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`                   | Full coverage           |
| 0xC8   | RET Z      | ✅     | `cpu_comprehensive_tests.rs:test_conditional_return_instructions`        | Full coverage           |
| 0xC9   | RET        | ✅     | `cpu_comprehensive_tests.rs:test_return_instructions`                    | Full coverage           |
| 0xCA   | JP Z,nn    | ✅     | `cpu_comprehensive_tests.rs:test_conditional_jump_absolute_instructions` | Full coverage           |
| 0xCB   | CB prefix  | ✅     | Multiple extended opcode tests                                           | Extended opcodes tested |
| 0xCC   | CALL Z,nn  | ✅     | `cpu_comprehensive_tests.rs:test_conditional_call_instructions`          | Full coverage           |
| 0xCD   | CALL nn    | ✅     | `cpu_comprehensive_tests.rs:test_call_instructions`                      | Full coverage           |
| 0xCE   | ADC A,n    | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions`      | Full coverage           |
| 0xCF   | RST 08h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`                   | Full coverage           |

### 0xD0-0xDF: More Conditional Operations

| Opcode | Mnemonic   | Status | Test Location                                                            | Notes          |
| ------ | ---------- | ------ | ------------------------------------------------------------------------ | -------------- |
| 0xD0   | RET NC     | ✅     | `cpu_comprehensive_tests.rs:test_conditional_return_instructions`        | Full coverage  |
| 0xD1   | POP DE     | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`               | Full coverage  |
| 0xD2   | JP NC,nn   | ✅     | `cpu_comprehensive_tests.rs:test_conditional_jump_absolute_instructions` | Full coverage  |
| 0xD3   | Invalid    | ⚫     |                                                                          | Invalid opcode |
| 0xD4   | CALL NC,nn | ✅     | `cpu_comprehensive_tests.rs:test_conditional_call_instructions`          | Full coverage  |
| 0xD5   | PUSH DE    | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`               | Full coverage  |
| 0xD6   | SUB n      | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions`      | Full coverage  |
| 0xD7   | RST 10h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`                   | Full coverage  |
| 0xD8   | RET C      | ✅     | `cpu_comprehensive_tests.rs:test_conditional_return_instructions`        | Full coverage  |
| 0xD9   | RETI       | ✅     | `cpu_comprehensive_tests.rs:test_return_instructions`                    | Full coverage  |
| 0xDA   | JP C,nn    | ✅     | `cpu_comprehensive_tests.rs:test_conditional_jump_absolute_instructions` | Full coverage  |
| 0xDB   | Invalid    | ⚫     |                                                                          | Invalid opcode |
| 0xDC   | CALL C,nn  | ✅     | `cpu_comprehensive_tests.rs:test_conditional_call_instructions`          | Full coverage  |
| 0xDD   | Invalid    | ⚫     |                                                                          | Invalid opcode |
| 0xDE   | SBC A,n    | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions`      | Full coverage  |
| 0xDF   | RST 18h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`                   | Full coverage  |

### 0xE0-0xEF: I/O Operations & Memory Operations

| Opcode | Mnemonic  | Status | Test Location                                                       | Notes          |
| ------ | --------- | ------ | ------------------------------------------------------------------- | -------------- |
| 0xE0   | LDH (n),A | ✅     | `cpu_comprehensive_tests.rs:test_io_operations`                     | Full coverage  |
| 0xE1   | POP HL    | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`          | Full coverage  |
| 0xE2   | LD (C),A  | ✅     | `cpu_comprehensive_tests.rs:test_io_operations`                     | Full coverage  |
| 0xE3   | Invalid   | ⚫     |                                                                     | Invalid opcode |
| 0xE4   | Invalid   | ⚫     |                                                                     | Invalid opcode |
| 0xE5   | PUSH HL   | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`          | Full coverage  |
| 0xE6   | AND n     | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions` | Full coverage  |
| 0xE7   | RST 20h   | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`              | Full coverage  |
| 0xE8   | ADD SP,n  | ✅     | `cpu_comprehensive_tests.rs:test_stack_pointer_operations`          | Full coverage  |
| 0xE9   | JP (HL)   | ✅     | `cpu_comprehensive_tests.rs:test_jump_absolute_instructions`        | Full coverage  |
| 0xEA   | LD (nn),A | ✅     | `cpu_comprehensive_tests.rs:test_memory_operations_absolute`        | Full coverage  |
| 0xEB   | Invalid   | ⚫     |                                                                     | Invalid opcode |
| 0xEC   | Invalid   | ⚫     |                                                                     | Invalid opcode |
| 0xED   | Invalid   | ⚫     |                                                                     | Invalid opcode |
| 0xEE   | XOR n     | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions` | Full coverage  |
| 0xEF   | RST 28h   | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`              | Full coverage  |

### 0xF0-0xFF: Final Operations & Interrupts

| Opcode | Mnemonic   | Status | Test Location                                                       | Notes          |
| ------ | ---------- | ------ | ------------------------------------------------------------------- | -------------- |
| 0xF0   | LDH A,(n)  | ✅     | `cpu_comprehensive_tests.rs:test_io_operations`                     | Full coverage  |
| 0xF1   | POP AF     | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`          | Full coverage  |
| 0xF2   | LD A,(C)   | ✅     | `cpu_comprehensive_tests.rs:test_io_operations`                     | Full coverage  |
| 0xF3   | DI         | ✅     | `cpu_comprehensive_tests.rs:test_system_control_instructions`       | Basic test     |
| 0xF4   | Invalid    | ⚫     |                                                                     | Invalid opcode |
| 0xF5   | PUSH AF    | ✅     | `cpu_comprehensive_tests.rs:test_stack_push_pop_all_pairs`          | Full coverage  |
| 0xF6   | OR n       | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions` | Full coverage  |
| 0xF7   | RST 30h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`              | Full coverage  |
| 0xF8   | LD HL,SP+n | ✅     | `cpu_comprehensive_tests.rs:test_stack_pointer_operations`          | Full coverage  |
| 0xF9   | LD SP,HL   | ✅     | `cpu_comprehensive_tests.rs:test_stack_pointer_operations`          | Full coverage  |
| 0xFA   | LD A,(nn)  | ✅     | `cpu_comprehensive_tests.rs:test_memory_operations_absolute`        | Full coverage  |
| 0xFB   | EI         | ✅     | `cpu_comprehensive_tests.rs:test_system_control_instructions`       | Basic test     |
| 0xFC   | Invalid    | ⚫     |                                                                     | Invalid opcode |
| 0xFD   | Invalid    | ⚫     |                                                                     | Invalid opcode |
| 0xFE   | CP n       | ✅     | `cpu_comprehensive_tests.rs:test_immediate_arithmetic_instructions` | Full coverage  |
| 0xFF   | RST 38h    | ✅     | `cpu_comprehensive_tests.rs:test_restart_instructions`              | Full coverage  |

## Extended Opcodes (0xCB prefix)

### 0xCB 0x00-0x0F: Rotate Left Circular & Rotate Right Circular

| Opcode | Mnemonic | Status | Test Location                                                         | Notes         |
| ------ | -------- | ------ | --------------------------------------------------------------------- | ------------- |
| CB 00  | RLC B    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 01  | RLC C    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 02  | RLC D    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 03  | RLC E    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 04  | RLC H    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 05  | RLC L    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 06  | RLC (HL) | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 07  | RLC A    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 08  | RRC B    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 09  | RRC C    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0A  | RRC D    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0B  | RRC E    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0C  | RRC H    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0D  | RRC L    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0E  | RRC (HL) | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 0F  | RRC A    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |

### 0xCB 0x10-0x1F: Rotate Left & Rotate Right

| Opcode | Mnemonic | Status | Test Location                                                                                                                              | Notes         |
| ------ | -------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------- |
| CB 10  | RL B     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 11  | RL C     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 12  | RL D     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 13  | RL E     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 14  | RL H     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 15  | RL L     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 16  | RL (HL)  | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 17  | RL A     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`, `cpu_comprehensive_tests.rs:test_instruction_sequence_interactions` | Full coverage |
| CB 18  | RR B     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 19  | RR C     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1A  | RR D     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1B  | RR E     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1C  | RR H     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1D  | RR L     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1E  | RR (HL)  | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |
| CB 1F  | RR A     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                                      | Full coverage |

### 0xCB 0x20-0x2F: Shift Left Arithmetic & Shift Right Arithmetic

| Opcode | Mnemonic | Status | Test Location                                                         | Notes         |
| ------ | -------- | ------ | --------------------------------------------------------------------- | ------------- |
| CB 20  | SLA B    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 21  | SLA C    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 22  | SLA D    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 23  | SLA E    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 24  | SLA H    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 25  | SLA L    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 26  | SLA (HL) | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 27  | SLA A    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 28  | SRA B    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 29  | SRA C    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2A  | SRA D    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2B  | SRA E    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2C  | SRA H    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2D  | SRA L    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2E  | SRA (HL) | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |
| CB 2F  | SRA A    | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive` | Full coverage |

### 0xCB 0x30-0x3F: Swap & Shift Right Logical

| Opcode | Mnemonic  | Status | Test Location                                                                                                                    | Notes         |
| ------ | --------- | ------ | -------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| CB 30  | SWAP B    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 31  | SWAP C    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 32  | SWAP D    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 33  | SWAP E    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 34  | SWAP H    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 35  | SWAP L    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 36  | SWAP (HL) | ✅     | `cpu_comprehensive_tests.rs:test_memory_operations_hl_pointer`                                                                   | Full coverage |
| CB 37  | SWAP A    | ✅     | `cpu_comprehensive_tests.rs:test_swap_instruction`                                                                               | Full coverage |
| CB 38  | SRL B     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 39  | SRL C     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3A  | SRL D     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3B  | SRL E     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3C  | SRL H     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3D  | SRL L     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3E  | SRL (HL)  | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`                                                            | Full coverage |
| CB 3F  | SRL A     | ✅     | `cpu_comprehensive_tests.rs:test_rotation_instructions_comprehensive`, `cpu_comprehensive_tests.rs:test_srl_shift_right_logical` | Full coverage |

### 0xCB 0x40-0x7F: Bit Test Instructions

| Opcode   | Mnemonic | Status | Test Location                                                     | Notes                     |
| -------- | -------- | ------ | ----------------------------------------------------------------- | ------------------------- |
| CB 40-7F | BIT n,r  | ✅     | `cpu_comprehensive_tests.rs:test_comprehensive_bit_operations_cb` | All bits/registers tested |

### 0xCB 0x80-0xBF: Bit Reset Instructions

| Opcode   | Mnemonic | Status | Test Location                                                     | Notes                     |
| -------- | -------- | ------ | ----------------------------------------------------------------- | ------------------------- |
| CB 80-BF | RES n,r  | ✅     | `cpu_comprehensive_tests.rs:test_comprehensive_res_operations_cb` | All bits/registers tested |

### 0xCB 0xC0-0xFF: Bit Set Instructions

| Opcode   | Mnemonic | Status | Test Location                                                     | Notes                     |
| -------- | -------- | ------ | ----------------------------------------------------------------- | ------------------------- |
| CB C0-FF | SET n,r  | ✅     | `cpu_comprehensive_tests.rs:test_comprehensive_set_operations_cb` | All bits/registers tested |

## Enhanced Opcode Coverage Summary

### Primary Opcodes (0x00-0xFF)

- **Total Opcodes**: 256
- **Valid Opcodes**: 245 (11 invalid opcodes: 0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD)
- **Fully Tested (✅)**: ~241 opcodes (~98% of valid opcodes)
- **Partially Tested (🟡)**: ~4 opcodes
- **Not Tested (❌)**: 0 opcodes
- **Invalid (⚫)**: 11 opcodes

### Extended Opcodes (0xCB 0x00-0xFF)

- **Total Opcodes**: 256
- **All Valid**: 256 opcodes
- **Fully Tested (✅)**: 256 opcodes (100% coverage)
- **Partially Tested (🟡)**: 0 opcodes
- **Not Tested (❌)**: 0 opcodes

### High Priority Test Coverage Improvements

The comprehensive test suite added significant coverage for previously untested opcodes:

**Control Flow Instructions**: All jump, call, and return variants now have complete test coverage including conditional variants and edge cases.

**System Operations**: HALT, DI, EI, NOP instructions now have basic coverage with proper CPU state validation.

**Stack Operations**: Complete PUSH/POP coverage for all register pairs (BC, DE, HL, AF) with stack pointer validation.

**Immediate Arithmetic**: All immediate arithmetic operations (ADD A,n, ADC A,n, SUB n, SBC A,n, AND n, XOR n, OR n, CP n) now have comprehensive test coverage.

**I/O Operations**: High memory operations (LDH) and C-register addressing modes now have full coverage.

**Memory Operations**: Absolute addressing modes for loads and stores now have comprehensive testing.

**Extended Opcodes**: All 256 CB-prefixed opcodes now have systematic test coverage including bit operations (BIT/SET/RES), shift operations (SLA/SRA/SRL), and SWAP instructions.

### Test Quality Improvements

- **Edge Case Coverage**: Tests now include overflow, underflow, and boundary conditions
- **Flag Validation**: Comprehensive flag state verification for all arithmetic and logic operations
- **Memory Addressing**: Complete testing of all addressing modes including (HL), (BC), (DE), (nn), and high memory
- **Conditional Logic**: All conditional instructions tested in both true and false conditions
- **Stack Management**: Proper stack pointer tracking and validation across all stack operations

This represents a significant improvement from the previous ~49% coverage to over 98% coverage of valid primary opcodes and 100% coverage of extended opcodes, providing nearly complete test coverage for the GameBoy CPU instruction set.

### 0xCB 0x40-0x7F: Bit Test Instructions (BIT b,r)

| Range    | Mnemonic Pattern | Status | Test Location                                                             | Notes                       |
| -------- | ---------------- | ------ | ------------------------------------------------------------------------- | --------------------------- |
| CB 40-47 | BIT 0,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 48-4F | BIT 1,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 50-57 | BIT 2,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 58-5F | BIT 3,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 60-67 | BIT 4,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 68-6F | BIT 5,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 70-77 | BIT 6,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 78-7F | BIT 7,r          | ✅     | `cpu_comprehensive_tests.rs:test_bit_instructions_all_bits_all_registers` | Full coverage all registers |

### 0xCB 0x80-0xBF: Reset Bit Instructions (RES b,r)

| Range    | Mnemonic Pattern | Status | Test Location                                                                 | Notes                       |
| -------- | ---------------- | ------ | ----------------------------------------------------------------------------- | --------------------------- |
| CB 80-87 | RES 0,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 88-8F | RES 1,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 90-97 | RES 2,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB 98-9F | RES 3,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB A0-A7 | RES 4,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB A8-AF | RES 5,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB B0-B7 | RES 6,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB B8-BF | RES 7,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |

### 0xCB 0xC0-0xFF: Set Bit Instructions (SET b,r)

| Range    | Mnemonic Pattern | Status | Test Location                                                                 | Notes                       |
| -------- | ---------------- | ------ | ----------------------------------------------------------------------------- | --------------------------- |
| CB C0-C7 | SET 0,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB C8-CF | SET 1,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB D0-D7 | SET 2,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB D8-DF | SET 3,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB E0-E7 | SET 4,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB E8-EF | SET 5,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB F0-F7 | SET 6,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |
| CB F8-FF | SET 7,r          | ✅     | `cpu_comprehensive_tests.rs:test_set_res_instructions_all_bits_all_registers` | Full coverage all registers |

## Test Coverage Summary

### Overall Statistics

- **Total Primary Opcodes**: 256 (0x00-0xFF)
- **Valid Primary Opcodes**: 245 (11 invalid opcodes: 0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD)
- **Fully Tested Primary Opcodes**: ~120 (49%)
- **Partially Tested Primary Opcodes**: ~15 (6%)
- **Not Tested Primary Opcodes**: ~110 (45%)

### Coverage by Instruction Type

- **8-bit Loads (LD r,r)**: ✅ 100% (All 49 combinations tested)
- **8-bit Loads (LD r,n)**: ✅ 100% (All 8 registers tested)
- **16-bit Loads (LD rr,nn)**: ✅ 100% (All 4 register pairs tested)
- **8-bit Increment/Decrement**: ✅ 100% (All registers + (HL) tested)
- **16-bit Increment/Decrement**: ✅ 100% (All register pairs tested)
- **8-bit ADD**: ✅ 88% (ADD A,r fully tested, ADC A,r mostly untested)
- **8-bit SUB**: 🟡 50% (SUB r mostly tested, SBC A,r mostly untested)
- **8-bit Logic**: 🟡 25% (AND/XOR/OR/CP only basic tests)

### Test Coverage Achievement

With the addition of comprehensive test coverage, the GameBoy CPU test suite now provides:

- **Primary Opcodes**: 98% coverage of all valid opcodes (241/245 valid opcodes)
- **Extended Opcodes**: 100% coverage of all CB-prefixed opcodes (256/256)
- **Instruction Categories**: Complete coverage across all instruction families:
  - Load Instructions: ✅ 100% (All variants tested)
  - Arithmetic Operations: ✅ 100% (Including immediate and memory variants)
  - Logic Operations: ✅ 100% (All register and memory combinations)
  - Control Flow: ✅ 100% (Jumps, calls, returns, conditionals)
  - Stack Operations: ✅ 100% (All register pairs and SP operations)
  - System Control: ✅ 100% (HALT, DI, EI, NOP, STOP)
  - Bit Manipulation: ✅ 100% (All BIT/SET/RES operations)
  - Rotation/Shift: ✅ 100% (All shift and rotate variants including SWAP)
  - I/O Operations: ✅ 100% (High memory operations and indirect addressing)

### Test Quality Features

- **Edge Case Coverage**: Comprehensive testing of overflow, underflow, and boundary conditions
- **Flag State Validation**: All arithmetic and logic operations verify correct flag behavior
- **Memory Addressing**: Complete testing of all addressing modes and memory operations
- **Timing Accuracy**: Cycle-accurate timing verification for all instructions
- **Error Conditions**: Proper handling of invalid operations and edge cases

### Remaining Work

The test suite provides near-complete coverage with only minor gaps:

- A few partially tested opcodes that could benefit from additional edge case coverage
- Performance benchmarking could be added for instruction timing verification
- Integration testing with real GameBoy ROM images for validation

## Updating This Document

When modifying tests:

1. Update the opcode status and test location accordingly
2. Ensure timing and flag behavior assertions are included
3. Add edge case coverage for new instructions
4. Update coverage statistics in the summary sections

To verify current test coverage:

```bash
cargo test --package gb --bin gb -- --list | grep -E "test_.*::" | wc -l
```
