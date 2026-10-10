use std::fmt;

use crate::bus::CpuBus;
#[cfg(test)]
use crate::scheduler::CycleScheduler;

pub const NMI_VECTOR: u16 = 0xFFFA;
pub const RESET_VECTOR: u16 = 0xFFFC;
pub const IRQ_BRK_VECTOR: u16 = 0xFFFE;

const OPCODE_BRK: u8 = 0x00;
const BRK_CYCLES: u8 = 7;

// NMI does not have an opcode, but it takes 7 cycles to complete.
const NMI_CYCLES: u8 = 7;

// IRQ does not have an opcode, but it takes 7 cycles to complete.
const IRQ_CYCLES: u8 = 7;

const OPCODE_RTI: u8 = 0x40;
const RTI_CYCLES: u8 = 6;

const STACK_BASE: u16 = 0x0100;

const OPCODE_NOP: u8 = 0xEA;
const NOP_CYCLES: u8 = 2;

const OPCODE_LDA_IMMEDIATE: u8 = 0xA9;
const LDA_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_LDA_ZERO_PAGE: u8 = 0xA5;
const LDA_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_STA_ZERO_PAGE: u8 = 0x85;
const STA_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_LDA_ABSOLUTE: u8 = 0xAD;
const LDA_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_LDA_ZERO_PAGE_X: u8 = 0xB5;
const LDA_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_STA_ZERO_PAGE_X: u8 = 0x95;
const STA_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_STA_ABSOLUTE: u8 = 0x8D;
const STA_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_LDX_IMMEDIATE: u8 = 0xA2;
const LDX_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_LDY_IMMEDIATE: u8 = 0xA0;
const LDY_IMMEDIATE_CYCLES: u8 = 2;

// For an absolute indexed read, the 6502 first adds X to the low address
// byte. It may read the provisional address before applying a carry to the
// high byte. If there is no carry, that read is already correct and the
// instruction finishes in four cycles. If there is a carry, the first read
// comes from the wrong page, so the CPU reads again from the corrected
// address on the fifth cycle.
const OPCODE_LDA_ABSOLUTE_X: u8 = 0xBD;
const LDA_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const LDA_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

// STA absolute,X follows this bus sequence:
// 1. Read the provisional address.
// 2. Complete the high-byte correction.
// 3. Write to the effective address.
const OPCODE_STA_ABSOLUTE_X: u8 = 0x9D;
const STA_ABSOLUTE_X_CYCLES: u8 = 5;

const OPCODE_TAX: u8 = 0xAA;
const TAX_CYCLES: u8 = 2;

const OPCODE_TAY: u8 = 0xA8;
const TAY_CYCLES: u8 = 2;

const OPCODE_TXA: u8 = 0x8A;
const TXA_CYCLES: u8 = 2;

const OPCODE_TYA: u8 = 0x98;
const TYA_CYCLES: u8 = 2;

const OPCODE_INX: u8 = 0xE8;
const INX_CYCLES: u8 = 2;

const OPCODE_INY: u8 = 0xC8;
const INY_CYCLES: u8 = 2;

const OPCODE_DEX: u8 = 0xCA;
const DEX_CYCLES: u8 = 2;

const OPCODE_DEY: u8 = 0x88;
const DEY_CYCLES: u8 = 2;

const OPCODE_CMP_IMMEDIATE: u8 = 0xC9;
const CMP_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_CMP_ZERO_PAGE: u8 = 0xC5;
const CMP_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_CMP_ZERO_PAGE_X: u8 = 0xD5;
const CMP_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_CMP_ABSOLUTE: u8 = 0xCD;
const CMP_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_CMP_ABSOLUTE_X: u8 = 0xDD;
const CMP_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const CMP_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_CMP_ABSOLUTE_Y: u8 = 0xD9;
const CMP_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const CMP_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_CMP_INDEXED_INDIRECT_X: u8 = 0xC1;
const CMP_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_CMP_INDIRECT_INDEXED_Y: u8 = 0xD1;
const CMP_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const CMP_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_CPX_IMMEDIATE: u8 = 0xE0;
const CPX_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_CPX_ZERO_PAGE: u8 = 0xE4;
const CPX_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_CPX_ABSOLUTE: u8 = 0xEC;
const CPX_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_CPY_IMMEDIATE: u8 = 0xC0;
const CPY_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_CPY_ZERO_PAGE: u8 = 0xC4;
const CPY_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_CPY_ABSOLUTE: u8 = 0xCC;
const CPY_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_BNE: u8 = 0xD0;
const OPCODE_BEQ: u8 = 0xF0;
const OPCODE_BCC: u8 = 0x90;
const OPCODE_BCS: u8 = 0xB0;
const OPCODE_BPL: u8 = 0x10;
const OPCODE_BMI: u8 = 0x30;
const OPCODE_BVC: u8 = 0x50;
const OPCODE_BVS: u8 = 0x70;

const BRANCH_BASE_CYCLES: u8 = 2;
const BRANCH_TAKEN_EXTRA_CYCLES: u8 = 1;
const BRANCH_PAGE_CROSS_EXTRA_CYCLES: u8 = 1;

const OPCODE_JMP_ABSOLUTE: u8 = 0x4C;
const JMP_ABSOLUTE_CYCLES: u8 = 3;

const OPCODE_JMP_INDIRECT: u8 = 0x6C;
const JMP_INDIRECT_CYCLES: u8 = 5;

// The original NMOS 6502 has a real hardware bug in JMP indirect when the
// indirect pointer ends at xxFF. For example, JMP ($02FF) reads the low byte
// from $02FF but reads the high byte from $0200 instead of $0300. The high
// byte wraps within the same page, so this behavior must be emulated rather
// than corrected as normal 16-bit pointer arithmetic.

const OPCODE_JSR_ABSOLUTE: u8 = 0x20;
const JSR_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_RTS: u8 = 0x60;
const RTS_CYCLES: u8 = 6;

const OPCODE_PHA: u8 = 0x48;
const PHA_CYCLES: u8 = 3;

const OPCODE_PLA: u8 = 0x68;
const PLA_CYCLES: u8 = 4;

const OPCODE_PHP: u8 = 0x08;
const PHP_CYCLES: u8 = 3;

const OPCODE_PLP: u8 = 0x28;
const PLP_CYCLES: u8 = 4;

// TSX transfers the one-byte stack pointer index, not the full address
// like $01FD. The 6502 stack pointer indexes 256 bytes in $0100-$01FF.
const OPCODE_TSX: u8 = 0xBA;
const TSX_CYCLES: u8 = 2;

// TXS only transfers the stack pointer index from X to SP. It does not push
// or pop data, access stack memory, or update the processor status flags.
const OPCODE_TXS: u8 = 0x9A;
const TXS_CYCLES: u8 = 2;

const OPCODE_CLC: u8 = 0x18;
const CLC_CYCLES: u8 = 2;

const OPCODE_SEC: u8 = 0x38;
const SEC_CYCLES: u8 = 2;

const OPCODE_CLI: u8 = 0x58;
const CLI_CYCLES: u8 = 2;

const OPCODE_CLV: u8 = 0xB8;
const CLV_CYCLES: u8 = 2;

const OPCODE_SEI: u8 = 0x78;
const SEI_CYCLES: u8 = 2;

const OPCODE_CLD: u8 = 0xD8;
const CLD_CYCLES: u8 = 2;

const OPCODE_SED: u8 = 0xF8;
const SED_CYCLES: u8 = 2;

// A = A + operand + Carry
const OPCODE_ADC_IMMEDIATE: u8 = 0x69;
const ADC_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_ADC_ZERO_PAGE: u8 = 0x65;
const ADC_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_ADC_ZERO_PAGE_X: u8 = 0x75;
const ADC_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_ADC_ABSOLUTE: u8 = 0x6D;
const ADC_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_ADC_ABSOLUTE_X: u8 = 0x7D;
const ADC_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const ADC_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_ADC_ABSOLUTE_Y: u8 = 0x79;
const ADC_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const ADC_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_ADC_INDEXED_INDIRECT_X: u8 = 0x61;
const ADC_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_ADC_INDIRECT_INDEXED_Y: u8 = 0x71;
const ADC_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const ADC_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

// A = A - operand - (1 - Carry) or A = A + NOT(operand) + Carry
const OPCODE_SBC_IMMEDIATE: u8 = 0xE9;
const SBC_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_SBC_ZERO_PAGE: u8 = 0xE5;
const SBC_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_SBC_ZERO_PAGE_X: u8 = 0xF5;
const SBC_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_SBC_ABSOLUTE: u8 = 0xED;
const SBC_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_SBC_ABSOLUTE_X: u8 = 0xFD;
const SBC_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const SBC_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_SBC_ABSOLUTE_Y: u8 = 0xF9;
const SBC_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const SBC_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_SBC_INDEXED_INDIRECT_X: u8 = 0xE1;
const SBC_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_SBC_INDIRECT_INDEXED_Y: u8 = 0xF1;
const SBC_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const SBC_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

// AND, ORA, and EOR update the Zero and Negative flags.
// BIT updates Zero, Overflow, and Negative, but does not change the
// accumulator. On the NES 6502, BIT has no immediate addressing mode;
// it only supports zero-page and absolute addressing.
// BIT's Negative flag comes directly from bit 7 of the memory value, not
// from bit 7 of A & memory. Its Overflow flag likewise comes directly from
// bit 6 of the memory value.
// But BIT's zero flag comes from if (A & memory == 0)
// Although BIT does not change the accumulator, it still reads the byte
// through the bus. On the NES, reading certain hardware registers can have
// side effects. BIT can therefore trigger a read side effect without
// changing a CPU register, but the target address must be chosen carefully.
const OPCODE_AND_IMMEDIATE: u8 = 0x29;
const AND_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_AND_INDEXED_INDIRECT_X: u8 = 0x21;
const AND_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_AND_ZERO_PAGE: u8 = 0x25;
const AND_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_AND_ZERO_PAGE_X: u8 = 0x35;
const AND_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_AND_ABSOLUTE: u8 = 0x2D;
const AND_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_AND_ABSOLUTE_X: u8 = 0x3D;
const AND_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const AND_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_AND_ABSOLUTE_Y: u8 = 0x39;
const AND_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const AND_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_AND_INDIRECT_INDEXED_Y: u8 = 0x31;
const AND_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const AND_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_ORA_IMMEDIATE: u8 = 0x09;
const ORA_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_ORA_ZERO_PAGE: u8 = 0x05;
const ORA_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_ORA_ZERO_PAGE_X: u8 = 0x15;
const ORA_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_ORA_ABSOLUTE: u8 = 0x0D;
const ORA_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_ORA_ABSOLUTE_X: u8 = 0x1D;
const ORA_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const ORA_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_ORA_ABSOLUTE_Y: u8 = 0x19;
const ORA_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const ORA_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_ORA_INDEXED_INDIRECT_X: u8 = 0x01;
const ORA_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_ORA_INDIRECT_INDEXED_Y: u8 = 0x11;
const ORA_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const ORA_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_EOR_IMMEDIATE: u8 = 0x49;
const EOR_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_EOR_ZERO_PAGE: u8 = 0x45;
const EOR_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_EOR_ZERO_PAGE_X: u8 = 0x55;
const EOR_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_EOR_ABSOLUTE: u8 = 0x4D;
const EOR_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_EOR_ABSOLUTE_X: u8 = 0x5D;
const EOR_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const EOR_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_EOR_ABSOLUTE_Y: u8 = 0x59;
const EOR_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const EOR_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_EOR_INDEXED_INDIRECT_X: u8 = 0x41;
const EOR_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_EOR_INDIRECT_INDEXED_Y: u8 = 0x51;
const EOR_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const EOR_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_BIT_ZERO_PAGE: u8 = 0x24;
const BIT_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_BIT_ABSOLUTE: u8 = 0x2C;
const BIT_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_ASL_ACCUMULATOR: u8 = 0x0A;
const ASL_ACCUMULATOR_CYCLES: u8 = 2;

const OPCODE_LSR_ACCUMULATOR: u8 = 0x4A;
const LSR_ACCUMULATOR_CYCLES: u8 = 2;

const OPCODE_ROL_ACCUMULATOR: u8 = 0x2A;
const ROL_ACCUMULATOR_CYCLES: u8 = 2;

const OPCODE_ROR_ACCUMULATOR: u8 = 0x6A;
const ROR_ACCUMULATOR_CYCLES: u8 = 2;

// Memory forms of ASL, LSR, ROL, and ROR are read-modify-write
// instructions. The real 6502 reads the old value, writes that old value
// once as a dummy write, then writes the shifted or rotated result. This
// matters when the target is a hardware register.
// The accumulator forms do not access the bus; they only transform A.

const OPCODE_ASL_ZERO_PAGE: u8 = 0x06;
const ASL_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_LSR_ZERO_PAGE: u8 = 0x46;
const LSR_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_ROL_ZERO_PAGE: u8 = 0x26;
const ROL_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_ROR_ZERO_PAGE: u8 = 0x66;
const ROR_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_ASL_ABSOLUTE: u8 = 0x0E;
const ASL_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_LSR_ABSOLUTE: u8 = 0x4E;
const LSR_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_ROL_ABSOLUTE: u8 = 0x2E;
const ROL_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_ROR_ABSOLUTE: u8 = 0x6E;
const ROR_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_INC_ZERO_PAGE: u8 = 0xE6;
const INC_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_DEC_ZERO_PAGE: u8 = 0xC6;
const DEC_ZERO_PAGE_CYCLES: u8 = 5;

const OPCODE_INC_ABSOLUTE: u8 = 0xEE;
const INC_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_DEC_ABSOLUTE: u8 = 0xCE;
const DEC_ABSOLUTE_CYCLES: u8 = 6;

const OPCODE_ASL_ABSOLUTE_X: u8 = 0x1E;
const ASL_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_LSR_ABSOLUTE_X: u8 = 0x5E;
const LSR_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_ROL_ABSOLUTE_X: u8 = 0x3E;
const ROL_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_ROR_ABSOLUTE_X: u8 = 0x7E;
const ROR_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_INC_ABSOLUTE_X: u8 = 0xFE;
const INC_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_DEC_ABSOLUTE_X: u8 = 0xDE;
const DEC_ABSOLUTE_X_CYCLES: u8 = 7;

const OPCODE_ASL_ZERO_PAGE_X: u8 = 0x16;
const ASL_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_LSR_ZERO_PAGE_X: u8 = 0x56;
const LSR_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_ROL_ZERO_PAGE_X: u8 = 0x36;
const ROL_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_ROR_ZERO_PAGE_X: u8 = 0x76;
const ROR_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_INC_ZERO_PAGE_X: u8 = 0xF6;
const INC_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_DEC_ZERO_PAGE_X: u8 = 0xD6;
const DEC_ZERO_PAGE_X_CYCLES: u8 = 6;

const OPCODE_LDA_ABSOLUTE_Y: u8 = 0xB9;
const LDA_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const LDA_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_STA_ABSOLUTE_Y: u8 = 0x99;
const STA_ABSOLUTE_Y_CYCLES: u8 = 5;

const OPCODE_LDX_ABSOLUTE: u8 = 0xAE;
const LDX_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_LDX_ABSOLUTE_Y: u8 = 0xBE;
const LDX_ABSOLUTE_Y_BASE_CYCLES: u8 = 4;
const LDX_ABSOLUTE_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_LDX_ZERO_PAGE: u8 = 0xA6;
const LDX_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_LDX_ZERO_PAGE_Y: u8 = 0xB6;
const LDX_ZERO_PAGE_Y_CYCLES: u8 = 4;

const OPCODE_STX_ABSOLUTE: u8 = 0x8E;
const STX_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_STX_ZERO_PAGE: u8 = 0x86;
const STX_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_STX_ZERO_PAGE_Y: u8 = 0x96;
const STX_ZERO_PAGE_Y_CYCLES: u8 = 4;

const OPCODE_LDY_ZERO_PAGE: u8 = 0xA4;
const LDY_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_LDY_ZERO_PAGE_X: u8 = 0xB4;
const LDY_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_STY_ABSOLUTE: u8 = 0x8C;
const STY_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_STY_ZERO_PAGE: u8 = 0x84;
const STY_ZERO_PAGE_CYCLES: u8 = 3;

const OPCODE_STY_ZERO_PAGE_X: u8 = 0x94;
const STY_ZERO_PAGE_X_CYCLES: u8 = 4;

const OPCODE_LDY_ABSOLUTE: u8 = 0xAC;
const LDY_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_LDY_ABSOLUTE_X: u8 = 0xBC;
const LDY_ABSOLUTE_X_BASE_CYCLES: u8 = 4;
const LDY_ABSOLUTE_X_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_LDA_INDEXED_INDIRECT_X: u8 = 0xA1;
const LDA_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_STA_INDEXED_INDIRECT_X: u8 = 0x81;
const STA_INDEXED_INDIRECT_X_CYCLES: u8 = 6;

const OPCODE_LDA_INDIRECT_INDEXED_Y: u8 = 0xB1;

const LDA_INDIRECT_INDEXED_Y_BASE_CYCLES: u8 = 5;
const LDA_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES: u8 = 1;

const OPCODE_STA_INDIRECT_INDEXED_Y: u8 = 0x91;
const STA_INDIRECT_INDEXED_Y_CYCLES: u8 = 6;

// Carry detects unsigned overflow, while Overflow detects a signed result
// outside the -128..=127 range. They are independent conditions.
// A sign change alone is not enough for signed overflow: it occurs when two
// operands with the same sign produce a result with the opposite sign.
// Therefore, adding operands with different signs, such as 2 + (-3), cannot
// set Overflow.
pub const FLAG_CARRY: u8 = 0b0000_0001;
pub const FLAG_ZERO: u8 = 0b0000_0010;
pub const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100;

// The decimal mode flag not used in CPU 2A03, but still present in the status register
pub const FLAG_DECIMAL: u8 = 0b0000_1000;

pub const FLAG_BREAK: u8 = 0b0001_0000;
pub const FLAG_UNUSED: u8 = 0b0010_0000;
pub const FLAG_OVERFLOW: u8 = 0b0100_0000;
pub const FLAG_NEGATIVE: u8 = 0b1000_0000;

// The B (Break) bit is not a physical CPU state like Carry or Zero.
// Internally, B is treated as 0 and the unused bit 5 is treated as 1.
// When PHP or BRK pushes a status byte, B is set to 1 and bit 5 is set to 1.
// When IRQ or NMI pushes a status byte, B is set to 0 and bit 5 is set to 1.
// PHP, BRK, IRQ, and NMI push a copy of the status; they do not change the
// internal status just by pushing it.
// When PLP pulls the status, B and bit 5 are not restored as real flags.

pub const RESET_STACK_POINTER: u8 = 0xFD;
pub const RESET_STATUS: u8 = FLAG_INTERRUPT_DISABLE | FLAG_UNUSED;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AbsoluteIndexedAddress {
    // Temporary address with the original high byte and the low byte
    // after X has been added.
    provisional: u16,

    // Final, correct 16-bit address.
    effective: u16,

    // Whether the base address and effective address have different
    // high bytes.
    page_crossed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuError {
    UnsupportedOpcode { opcode: u8, address: u16 },
}

impl fmt::Display for CpuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedOpcode { opcode, address } => {
                write!(
                    formatter,
                    "opcode ${opcode:02X} in address \
                     ${address:04X} not implemented yet",
                )
            }
        }
    }
}

impl std::error::Error for CpuError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cpu {
    a: u8,
    x: u8,
    y: u8,
    sp: u8,
    pc: u16,
    status: u8, // status register often called P register

    // Internal CPU latch: stores an NMI edge that has already been detected.
    nmi_pending: bool,

    // Current level of the IRQ input. IRQ remains level-sensitive: this field
    // reflects whether the external source is asserting the line now. It is
    // not a queue or a latch.
    //
    // This is separate from FLAG_INTERRUPT_DISABLE. The IRQ line records
    // whether an external device is requesting an IRQ; FLAG_INTERRUPT_DISABLE
    // only controls whether the CPU currently accepts that request. An IRQ
    // may therefore remain asserted while the I flag temporarily blocks it.
    irq_line_asserted: bool,

    // Result of the CPU's IRQ polling. Once polling observes an asserted IRQ
    // while I is clear, this records that IRQ should be serviced at the next
    // instruction boundary. This does not make IRQ edge-sensitive; it only
    // preserves the timing decision made by the level-sensitive poll.
    irq_poll_pending: bool,

    #[cfg(test)]
    irq_poll_count: usize,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: RESET_STACK_POINTER,
            pc: 0,
            status: RESET_STATUS,

            nmi_pending: false,
            irq_line_asserted: false,
            irq_poll_pending: false,

            #[cfg(test)]
            irq_poll_count: 0,
        }
    }

    pub fn a(&self) -> u8 {
        self.a
    }

    pub fn x(&self) -> u8 {
        self.x
    }

    pub fn y(&self) -> u8 {
        self.y
    }

    pub fn sp(&self) -> u8 {
        self.sp
    }

    pub fn pc(&self) -> u16 {
        self.pc
    }

    pub fn status(&self) -> u8 {
        self.status
    }

    pub fn get_flag(&self, flag: u8) -> bool {
        self.status & flag != 0
    }

    fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
    }

    fn update_zero_and_negative_flags(&mut self, value: u8) {
        self.set_flag(FLAG_ZERO, value == 0);
        self.set_flag(FLAG_NEGATIVE, value & 0x80 != 0);
    }

    fn read_u16(bus: &mut CpuBus, address: u16) -> u16 {
        let low = u16::from(bus.read(address));
        let high = u16::from(bus.read(address.wrapping_add(1)));

        low | (high << 8)
    }

    // NMI is edge-sensitive: the CPU reacts to a signal transition,
    // typically the active high-to-low transition on the NES NMI line.
    // Keeping the line active does not repeatedly trigger NMI; a new edge
    // is required after the line returns to its inactive state.
    //
    // IRQ is level-sensitive: the CPU observes whether the IRQ line remains
    // active. If IRQ is still asserted after the handler returns and the
    // Interrupt Disable flag is clear, another IRQ can be serviced.
    //
    // On the NES, the CPU's NMI line is connected to the PPU and is
    // typically used to signal the start of VBlank. NMI is edge-sensitive:
    // A signal transition can occur in the middle of an instruction. It
    // latches a request inside the CPU, but the request is serviced only
    // after the current instruction finishes. NMI cannot be blocked by the
    // Interrupt Disable flag.
    pub fn request_nmi(&mut self) {
        self.nmi_pending = true;
    }

    pub fn nmi_pending(&self) -> bool {
        self.nmi_pending
    }

    pub fn reset(&mut self, bus: &mut CpuBus) {
        self.a = 0;
        self.x = 0;
        self.y = 0;

        self.sp = RESET_STACK_POINTER;
        self.status = RESET_STATUS;

        self.pc = Self::read_u16(bus, RESET_VECTOR);

        self.nmi_pending = false;
        self.irq_poll_pending = false;
    }

    pub fn set_irq_line(&mut self, asserted: bool) {
        self.irq_line_asserted = asserted;
    }

    pub fn irq_line_asserted(&self) -> bool {
        self.irq_line_asserted
    }

    pub fn irq_poll_pending(&self) -> bool {
        self.irq_poll_pending
    }

    #[cfg(test)]
    fn clear_irq_poll_count(&mut self) {
        self.irq_poll_count = 0;
    }

    #[cfg(test)]
    fn irq_poll_count(&self) -> usize {
        self.irq_poll_count
    }

    fn poll_irq_with_interrupt_disable(&mut self, interrupt_disable: bool) {
        #[cfg(test)]
        {
            self.irq_poll_count += 1;
        }

        if self.irq_line_asserted && !interrupt_disable {
            self.irq_poll_pending = true;
        }
    }

    fn poll_irq(&mut self) {
        let interrupt_disable = self.get_flag(FLAG_INTERRUPT_DISABLE);

        self.poll_irq_with_interrupt_disable(interrupt_disable);
    }

    // RTI does not use this function
    fn irq_poll_uses_old_i(opcode: u8) -> bool {
        matches!(opcode, OPCODE_CLI | OPCODE_SEI | OPCODE_PLP)
    }

    fn is_branch_opcode(opcode: u8) -> bool {
        matches!(
            opcode,
            OPCODE_BCC
                | OPCODE_BCS
                | OPCODE_BEQ
                | OPCODE_BMI
                | OPCODE_BNE
                | OPCODE_BPL
                | OPCODE_BVC
                | OPCODE_BVS
        )
    }

    fn poll_irq_after_instruction(&mut self, opcode: u8, interrupt_disable_before: bool) {
        // BRK have its own polling sequence,
        // so it does not use the normal polling logic.
        if opcode == OPCODE_BRK {
            self.irq_poll_pending = false;
            return;
        }

        if Self::is_branch_opcode(opcode) {
            return;
        }

        let interrupt_disable_for_poll = if Self::irq_poll_uses_old_i(opcode) {
            interrupt_disable_before
        } else {
            self.get_flag(FLAG_INTERRUPT_DISABLE)
        };

        self.poll_irq_with_interrupt_disable(interrupt_disable_for_poll);
    }

    fn fetch_byte(&mut self, bus: &mut CpuBus) -> u8 {
        let value = bus.read(self.pc);

        // Add the wrapping_add to avoid overflow when pc is 0xFFFF, so we dont use + 1 directly
        self.pc = self.pc.wrapping_add(1);

        value
    }

    fn read_immediate_operand(&mut self, bus: &mut CpuBus) -> u8 {
        self.fetch_byte(bus)
    }

    fn zero_page_address(&mut self, bus: &mut CpuBus) -> u16 {
        u16::from(self.fetch_byte(bus))
    }

    fn read_u16_zero_page(bus: &mut CpuBus, address: u8) -> u16 {
        let low_address = u16::from(address);

        let high_address = u16::from(address.wrapping_add(1));

        let low = bus.read(low_address);

        let high = bus.read(high_address);

        u16::from_le_bytes([low, high])
    }

    fn indexed_indirect_x_address(&mut self, bus: &mut CpuBus) -> u16 {
        let base = self.fetch_byte(bus);

        // Dummy zero-page read is performed before X is added.
        let _ = bus.read(u16::from(base));

        let pointer_address = base.wrapping_add(self.x);

        Self::read_u16_zero_page(bus, pointer_address)
    }

    fn indirect_indexed_y_address_parts(&mut self, bus: &mut CpuBus) -> AbsoluteIndexedAddress {
        let pointer_address = self.fetch_byte(bus);

        let base = Self::read_u16_zero_page(bus, pointer_address);

        let index = self.y;

        Self::indexed_address_parts(base, index)
    }

    fn indirect_indexed_y_read_address(&mut self, bus: &mut CpuBus) -> (u16, bool) {
        let indexed = self.indirect_indexed_y_address_parts(bus);

        if indexed.page_crossed {
            let _ = bus.read(indexed.provisional);
        }

        (indexed.effective, indexed.page_crossed)
    }

    fn indirect_indexed_y_write_address(&mut self, bus: &mut CpuBus) -> u16 {
        let indexed = self.indirect_indexed_y_address_parts(bus);

        // Store always performs a dummy read
        // from the provisional address
        // before writing to the effective address.
        let _ = bus.read(indexed.provisional);

        indexed.effective
    }

    fn jmp_indirect_high_address(pointer: u16) -> u16 {
        let page = pointer & 0xFF00;

        let next_low = (pointer as u8).wrapping_add(1);

        page | u16::from(next_low)
    }

    fn read_u16_jmp_indirect(bus: &mut CpuBus, pointer: u16) -> u16 {
        let low = bus.read(pointer);

        let high_address = Self::jmp_indirect_high_address(pointer);

        let high = bus.read(high_address);

        // Equivalent to u16::from(low) | u16::from(high << 8), but uses from_le_bytes for clarity
        u16::from_le_bytes([low, high])
    }

    fn zero_page_x_address(&mut self, bus: &mut CpuBus) -> u16 {
        let base = self.fetch_byte(bus);

        let base_address = u16::from(base);

        // Dummy read from base memory before
        // register X added.
        let _ = bus.read(base_address);

        // effective address
        let effective = base.wrapping_add(self.x);

        u16::from(effective)
    }

    fn zero_page_y_address(&mut self, bus: &mut CpuBus) -> u16 {
        let base = self.fetch_byte(bus);

        let base_address = u16::from(base);

        // Dummy read from base memory before
        // register Y is added.
        let _ = bus.read(base_address);

        let effective = base.wrapping_add(self.y);

        u16::from(effective)
    }

    fn absolute_address(&mut self, bus: &mut CpuBus) -> u16 {
        self.fetch_u16(bus)
    }

    fn indexed_address_parts(base: u16, index: u8) -> AbsoluteIndexedAddress {
        let base_low = base as u8;

        let indexed_low = base_low.wrapping_add(index);

        let provisional = (base & 0xFF00) | u16::from(indexed_low);

        let effective = base.wrapping_add(u16::from(index));

        let page_crossed = Self::page_crossed(base, effective);

        AbsoluteIndexedAddress {
            provisional,
            effective,
            page_crossed,
        }
    }

    fn absolute_indexed_address_parts(
        &mut self,
        bus: &mut CpuBus,
        index: u8,
    ) -> AbsoluteIndexedAddress {
        let base = self.fetch_u16(bus);

        Self::indexed_address_parts(base, index)
    }

    fn absolute_indexed_read_address(&mut self, bus: &mut CpuBus, index: u8) -> (u16, bool) {
        let indexed = self.absolute_indexed_address_parts(bus, index);

        if indexed.page_crossed {
            let _ = bus.read(indexed.provisional);
        }

        (indexed.effective, indexed.page_crossed)
    }

    fn absolute_indexed_write_address(&mut self, bus: &mut CpuBus, index: u8) -> u16 {
        let indexed = self.absolute_indexed_address_parts(bus, index);

        // Absolute indexed store always
        // performs a dummy read before the final write.
        let _ = bus.read(indexed.provisional);

        indexed.effective
    }

    fn absolute_x_address_parts(&mut self, bus: &mut CpuBus) -> AbsoluteIndexedAddress {
        let index = self.x;

        self.absolute_indexed_address_parts(bus, index)
    }

    fn absolute_x_read_address(&mut self, bus: &mut CpuBus) -> (u16, bool) {
        let index = self.x;

        self.absolute_indexed_read_address(bus, index)
    }

    fn absolute_x_write_address(&mut self, bus: &mut CpuBus) -> u16 {
        let index = self.x;

        self.absolute_indexed_write_address(bus, index)
    }

    fn absolute_y_address_parts(&mut self, bus: &mut CpuBus) -> AbsoluteIndexedAddress {
        let index = self.y;

        self.absolute_indexed_address_parts(bus, index)
    }

    fn absolute_y_read_address(&mut self, bus: &mut CpuBus) -> (u16, bool) {
        let index = self.y;

        self.absolute_indexed_read_address(bus, index)
    }

    fn absolute_y_write_address(&mut self, bus: &mut CpuBus) -> u16 {
        let index = self.y;

        self.absolute_indexed_write_address(bus, index)
    }

    fn fetch_u16(&mut self, bus: &mut CpuBus) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        let high = u16::from(self.fetch_byte(bus));

        low | (high << 8)
    }

    fn stack_address(&self) -> u16 {
        STACK_BASE + u16::from(self.sp)
    }

    fn stack_dummy_read(&self, bus: &mut CpuBus) {
        let address = self.stack_address();

        let _ = bus.read(address);
    }

    fn stack_push(&mut self, bus: &mut CpuBus, value: u8) {
        let address = self.stack_address();

        bus.write(address, value);

        self.sp = self.sp.wrapping_sub(1);
    }

    fn stack_pop(&mut self, bus: &mut CpuBus) -> u8 {
        self.sp = self.sp.wrapping_add(1);

        let address = self.stack_address();

        bus.read(address)
    }

    fn stack_push_u16(&mut self, bus: &mut CpuBus, value: u16) {
        let high = (value >> 8) as u8;
        let low = value as u8;

        self.stack_push(bus, high);
        self.stack_push(bus, low);
    }

    fn stack_pop_u16(&mut self, bus: &mut CpuBus) -> u16 {
        let low = u16::from(self.stack_pop(bus));

        let high = u16::from(self.stack_pop(bus));

        low | (high << 8)
    }

    fn jsr(&mut self, bus: &mut CpuBus, target: u16) {
        let return_address = self.pc.wrapping_sub(1);

        self.stack_push_u16(bus, return_address);

        self.pc = target;
    }

    fn rts(&mut self, bus: &mut CpuBus) {
        let return_address = self.stack_pop_u16(bus);

        self.pc = return_address.wrapping_add(1);
    }

    fn brk(&mut self, bus: &mut CpuBus) {
        // BRK takes seven CPU cycles:
        // Cycle 1: fetch the BRK opcode.
        // Cycle 2: read and discard the signature byte; PC advances past it.
        // Cycle 3: push the high byte of PC.
        // Cycle 4: push the low byte of PC.
        // Cycle 5: push the status with B = 1.
        // Cycle 6: read the vector low byte from $FFFE and set Interrupt Disable.
        // Cycle 7: read the vector high byte from $FFFF.
        let _signature = self.fetch_byte(bus);

        let return_address = self.pc;
        self.stack_push_u16(bus, return_address);

        // True because BRK sets the B flag in the pushed status byte, but the internal status does not change.
        let value = self.status_for_stack(true);
        self.stack_push(bus, value);

        // Fetch low first, then set the I flag, then fetch high. This is the order of operations on real hardware.
        let low = u16::from(bus.read(IRQ_BRK_VECTOR));

        self.set_flag(FLAG_INTERRUPT_DISABLE, true);

        let high = u16::from(bus.read(IRQ_BRK_VECTOR + 1));

        self.pc = low | (high << 8);
    }

    fn service_nmi(&mut self, bus: &mut CpuBus) {
        // The request is considered serviced.
        self.nmi_pending = false;

        // If NMI and IRQ are both pending at the end of an instruction, NMI
        // is serviced first and the pending IRQ decision is discarded. If
        // the IRQ line is still asserted, IRQ can be detected again during a
        // later polling step.
        self.irq_poll_pending = false;

        self.service_hardware_interrupt(bus, NMI_VECTOR);
    }

    fn service_irq(&mut self, bus: &mut CpuBus) {
        self.irq_poll_pending = false;

        self.service_hardware_interrupt(bus, IRQ_BRK_VECTOR);
    }

    // NMI hijacking and an edge arriving exactly during vector fetch are not
    // modeled at this stage. This is subtler hardware behavior. NESdev
    // documents that vector selection can be affected by an NMI arriving at
    // certain points in the IRQ/BRK sequence, but we intentionally defer this
    // until the basic interrupt architecture is stable.
    fn service_hardware_interrupt(&mut self, bus: &mut CpuBus, vector: u16) {
        // Cycle 1:
        // The CPU reads the next opcode,
        // but discards it.
        //
        // The PC is not incremented.
        let _ = bus.read(self.pc);

        // Cycle 2:
        // The CPU reads the same PC address again.
        //
        // The PC is still not incremented.
        let _ = bus.read(self.pc);

        // Cycles 3 and 4:
        // The hardware interrupt saves the current PC,
        // not PC + 1 or PC + 2.
        self.stack_push_u16(bus, self.pc);

        // Cycle 5:
        // IRQ and NMI push B = 0 and U = 1.
        //
        // The pushed I value is the old value.
        let stacked_status = self.status_for_stack(false);
        self.stack_push(bus, stacked_status);

        // Cycle 6:
        let vector_low = bus.read(vector);

        // The hardware sets Interrupt Disable
        // while fetching the vector.
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);

        // Cycle 7:
        let vector_high = bus.read(vector.wrapping_add(1));

        self.pc = u16::from_le_bytes([vector_low, vector_high]);
    }

    fn rti(&mut self, bus: &mut CpuBus) {
        // RTI takes six CPU cycles:
        // Cycle 1: fetch the RTI opcode.
        // Cycle 2: perform a dummy read of the next byte.
        // Cycle 3: perform a dummy read from the stack.
        // Cycle 4: pull the processor status.
        // Cycle 5: pull the low byte of PC.
        // Cycle 6: pull the high byte of PC.
        //
        // The I flag restored by RTI is already effective for IRQ polling
        // at the end of RTI. Unlike CLI, SEI, and PLP, RTI does not delay the
        // effect of the restored I value by one additional instruction.
        let _ = self.fetch_byte(bus);
        self.stack_dummy_read(bus);

        let status = self.stack_pop(bus);
        self.restore_status_from_stack(status);
        let return_address = self.stack_pop_u16(bus);

        self.pc = return_address;
    }

    fn lda(&mut self, value: u8) {
        self.a = value;
        self.update_zero_and_negative_flags(value);
    }

    fn ldx(&mut self, value: u8) {
        self.x = value;
        self.update_zero_and_negative_flags(value);
    }

    fn ldy(&mut self, value: u8) {
        self.y = value;
        self.update_zero_and_negative_flags(value);
    }

    fn tax(&mut self) {
        let value = self.a;
        self.ldx(value);
    }

    fn tay(&mut self) {
        let value = self.a;
        self.ldy(value);
    }

    fn txa(&mut self) {
        let value = self.x;
        self.lda(value);
    }

    fn tya(&mut self) {
        let value = self.y;
        self.lda(value);
    }

    fn tsx(&mut self) {
        let value = self.sp;

        self.ldx(value);
    }

    fn txs(&mut self) {
        self.sp = self.x;
    }

    fn sta(&mut self, bus: &mut CpuBus, address: u16) {
        bus.write(address, self.a);
    }

    fn stx(&mut self, bus: &mut CpuBus, address: u16) {
        bus.write(address, self.x);
    }

    fn sty(&mut self, bus: &mut CpuBus, address: u16) {
        bus.write(address, self.y);
    }

    fn inx(&mut self) {
        self.x = self.x.wrapping_add(1);
        self.update_zero_and_negative_flags(self.x);
    }

    fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        self.update_zero_and_negative_flags(self.y);
    }

    fn increment(&mut self, value: u8) -> u8 {
        let result = value.wrapping_add(1);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn dex(&mut self) {
        self.x = self.x.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.x);
    }

    fn dey(&mut self) {
        self.y = self.y.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.y);
    }

    fn decrement(&mut self, value: u8) -> u8 {
        let result = value.wrapping_sub(1);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn compare(&mut self, register: u8, value: u8) {
        let result = register.wrapping_sub(value);

        // Carry = 1 means no borrow
        self.set_flag(FLAG_CARRY, register >= value);

        self.set_flag(FLAG_ZERO, register == value);

        self.set_flag(FLAG_NEGATIVE, result & 0x80 != 0);
    }

    fn cmp(&mut self, value: u8) {
        self.compare(self.a, value);
    }

    fn cpx(&mut self, value: u8) {
        self.compare(self.x, value);
    }

    fn cpy(&mut self, value: u8) {
        self.compare(self.y, value);
    }

    fn clc(&mut self) {
        self.set_flag(FLAG_CARRY, false);
    }

    fn sec(&mut self) {
        self.set_flag(FLAG_CARRY, true);
    }

    // IRQ is polled near the end of an instruction. The polling result
    // determines what happens at the following instruction boundary.
    //
    // Example:
    //
    //     CLI          // starts with I = 1
    //     NOP
    //     LDA #$42
    //
    // During CLI's IRQ poll, the CPU still observes the old I = 1, so IRQ
    // is not accepted. CLI then changes I to 0. NOP is still executed next.
    // During NOP's IRQ poll, the CPU observes I = 0, so IRQ is recognized.
    // At the following boundary, the CPU enters the IRQ handler.
    //
    // SEI has the opposite quirk. If I starts at 0 and IRQ becomes relevant
    // during SEI, SEI changes the status register to I = 1, but that
    // instruction's IRQ poll still uses the old I = 0. The IRQ can therefore
    // still be accepted after SEI, even though the status register already
    // shows I = 1 when the interrupt sequence begins.
    fn cli(&mut self) {
        self.set_flag(FLAG_INTERRUPT_DISABLE, false);
    }

    fn sei(&mut self) {
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
    }

    fn page_crossed(first: u16, second: u16) -> bool {
        first & 0xFF00 != second & 0xFF00
    }

    fn relative_offset(&mut self, bus: &mut CpuBus) -> i8 {
        // First polling point before cycle 2 in branch instructions, cycle 2 is fetching the offset byte
        self.poll_irq();

        self.fetch_byte(bus) as i8
    }

    fn branch_relative(&mut self, bus: &mut CpuBus, condition: bool, offset: i8) -> u8 {
        // Branch condition evaluation and interrupt polling are separate.
        // The branch checks its flag directly to decide whether it is taken;
        // IRQ/NMI polling does not decide the branch outcome. On real 6502
        // hardware, interrupt polling occurs at specific cycle points while
        // the branch is being completed, and the branch still finishes before
        // an accepted interrupt sequence begins.
        //
        // PCH means Program Counter High byte: the upper eight bits of the
        // 16-bit PC. A page-crossing branch needs an additional cycle to fix
        // up this high byte after the low-byte addition wraps around.
        if !condition {
            return BRANCH_BASE_CYCLES;
        }

        // PC already points to the byte after the branch opcode and offset.
        // The branch target is calculated from this address, not from the
        // opcode or operand address.
        let previous_pc = self.pc;

        // A taken branch performs a dummy read from the sequential PC before
        // applying the signed offset. This is a real bus cycle, not a read
        // needed by the branch algorithm.
        let _ = bus.read(previous_pc);

        // Target address = address after the operand + signed offset.
        let target = previous_pc.wrapping_add_signed(i16::from(offset));
        let page_crossed = Self::page_crossed(previous_pc, target);
        let mut cpu_cycles = BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES;

        if page_crossed {
            // Polling occurs again during the page-crossing cycle
            self.poll_irq();
            cpu_cycles += BRANCH_PAGE_CROSS_EXTRA_CYCLES;

            // During the page-crossing cycle, the CPU still uses the old PCH
            // with the target low byte. This provisional address is another
            // dummy read before the final target address is used.
            let provisional = (previous_pc & 0xFF00) | (target & 0x00FF);

            let _ = bus.read(provisional);
        }

        self.pc = target;

        cpu_cycles
    }

    fn jmp(&mut self, address: u16) {
        self.pc = address;
    }

    fn status_for_stack(&self, break_flag: bool) -> u8 {
        // The internal status contains six real flags: N, V, D, I, Z, and C.
        // The stack byte also needs the synthetic U and B bits, so U is forced
        // to 1 here and B is set below according to the push context.
        let mut value = self.status | FLAG_UNUSED;

        if break_flag {
            value |= FLAG_BREAK;
        } else {
            value &= !FLAG_BREAK;
        }

        value
    }

    fn restore_status_from_stack(&mut self, value: u8) {
        self.status = (value & !(FLAG_BREAK | FLAG_UNUSED)) | FLAG_UNUSED;
    }

    fn pha(&mut self, bus: &mut CpuBus) {
        // PHA performs a dummy read from the next CPU address before
        // writing the accumulator to the stack.
        let _ = bus.read(self.pc);

        self.stack_push(bus, self.a);
    }

    fn pla(&mut self, bus: &mut CpuBus) {
        // PLA performs a dummy read from the current stack address before
        // incrementing SP and reading the actual value.
        let _ = bus.read(self.stack_address());

        let value = self.stack_pop(bus);

        self.lda(value);
    }

    fn php(&mut self, bus: &mut CpuBus) {
        // PHP performs a dummy read from the next CPU address before
        // writing the processor status to the stack.
        let _ = bus.read(self.pc);

        let value = self.status_for_stack(true);

        self.stack_push(bus, value);
    }

    fn plp(&mut self, bus: &mut CpuBus) {
        // The I flag is restored immediately, but on real hardware a change
        // to Interrupt Disable caused by PLP affects IRQ polling only after
        // one instruction. The interrupt handling is delayed; the I value is
        // not delayed. Since IRQ polling is not implemented yet, this delay
        // cannot be modeled meaningfully. Handle it with interrupt timing.
        // Before the actual pop, PLP performs a dummy read from the current
        // stack address without changing SP.
        let _ = bus.read(self.stack_address());

        let value = self.stack_pop(bus);

        self.restore_status_from_stack(value);
    }

    fn adc(&mut self, value: u8) {
        let accumulator = self.a;

        let carry_in: u16 = if self.get_flag(FLAG_CARRY) { 1 } else { 0 };

        let sum = u16::from(accumulator) + u16::from(value) + carry_in;

        let result = sum as u8;

        self.set_flag(FLAG_CARRY, sum > u16::from(u8::MAX));

        // ^ is XOR bitwise operator, returns 1 if the bit different
        let overflow = ((accumulator ^ result) & (value ^ result) & 0x80) != 0;

        self.set_flag(FLAG_OVERFLOW, overflow);

        self.a = result;

        self.update_zero_and_negative_flags(result);
    }

    fn sbc(&mut self, value: u8) {
        let accumulator = self.a;

        // In SBC, Carry has an inverted borrow meaning:
        // C = 1 means no borrow enters this subtraction, while C = 0
        // means one borrow enters it. Therefore the operation is
        // A - value - (1 - C).
        // At the first, least-significant bit, 0 - 1 starts with no borrow
        // input, produces result bit 1, and creates a borrow output. That
        // borrow is then passed to the next more-significant bit. For a
        // multi-byte subtraction, the borrow output from the lower byte is
        // represented as C = 0 and becomes the borrow input of the next SBC.
        // The 6502 can reuse the same binary adder as ADC by inverting the
        // operand: A - value - (1 - C) is equivalent to A + !value + C.
        // Therefore, SBC is logically ADC with a bitwise-NOT operand, while
        // the carry flag supplies the inverted borrow input.
        let borrow_in: i16 = if self.get_flag(FLAG_CARRY) { 0 } else { 1 };

        let difference = i16::from(accumulator) - i16::from(value) - borrow_in;

        let result = difference as u8;

        self.set_flag(FLAG_CARRY, difference >= 0);

        // Signed overflow happens when A and value have different signs,
        // but the result gets a sign different from A. This means the
        // mathematical result is outside the signed 8-bit range
        // -128..=127. For example, $80 - $01 means -128 - 1 = -129,
        // which wraps to $7F and sets Overflow. A borrow by itself does
        // not set Overflow; Carry and Overflow describe different things.
        let overflow = ((accumulator ^ result) & (accumulator ^ value) & 0x80) != 0;

        self.set_flag(FLAG_OVERFLOW, overflow);

        self.a = result;

        self.update_zero_and_negative_flags(result);
    }

    fn and_accumulator(&mut self, value: u8) {
        let result = self.a & value;

        self.a = result;

        self.update_zero_and_negative_flags(result);
    }

    fn ora(&mut self, value: u8) {
        let result = self.a | value;

        self.a = result;

        self.update_zero_and_negative_flags(result);
    }

    fn eor(&mut self, value: u8) {
        let result = self.a ^ value;

        self.a = result;

        self.update_zero_and_negative_flags(result);
    }

    fn bit_test(&mut self, value: u8) {
        let result = self.a & value;

        self.set_flag(FLAG_ZERO, result == 0);

        self.set_flag(FLAG_OVERFLOW, value & 0x40 != 0);

        self.set_flag(FLAG_NEGATIVE, value & 0x80 != 0);
    }

    fn asl(&mut self, value: u8) -> u8 {
        let carry_out = value & 0x80 != 0;

        let result = value << 1;

        self.set_flag(FLAG_CARRY, carry_out);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn asl_accumulator(&mut self) {
        let value = self.a;
        let result = self.asl(value);

        self.a = result;
    }

    fn lsr(&mut self, value: u8) -> u8 {
        let carry_out = value & 0x01 != 0;

        let result = value >> 1;

        self.set_flag(FLAG_CARRY, carry_out);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn lsr_accumulator(&mut self) {
        let value = self.a;
        let result = self.lsr(value);

        self.a = result;
    }

    fn rol(&mut self, value: u8) -> u8 {
        let carry_in = if self.get_flag(FLAG_CARRY) { 1 } else { 0 };

        let carry_out = value & 0x80 != 0;

        let result = (value << 1) | carry_in;

        self.set_flag(FLAG_CARRY, carry_out);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn rol_accumulator(&mut self) {
        let value = self.a;
        let result = self.rol(value);

        self.a = result;
    }

    fn ror(&mut self, value: u8) -> u8 {
        let carry_in = if self.get_flag(FLAG_CARRY) {
            0x80
        } else {
            0x00
        };

        let carry_out = value & 0x01 != 0;

        let result = (value >> 1) | carry_in;

        self.set_flag(FLAG_CARRY, carry_out);

        self.update_zero_and_negative_flags(result);

        result
    }

    fn ror_accumulator(&mut self) {
        let value = self.a;
        let result = self.ror(value);

        self.a = result;
    }

    fn read_modify_write(
        &mut self,
        bus: &mut CpuBus,
        address: u16,
        operation: fn(&mut Self, u8) -> u8,
    ) {
        let old_value = bus.read(address);

        // Dummy write read-modify-write
        // in NMOS 6502.
        bus.write(address, old_value);

        let new_value = operation(self, old_value);

        bus.write(address, new_value);
    }

    fn absolute_x_rmw_address(&mut self, bus: &mut CpuBus) -> u16 {
        let indexed = self.absolute_x_address_parts(bus);

        // Every absolute,X read-modify-write instruction:
        // - is three bytes long;
        // - always takes seven cycles;
        // - does not receive an additional page-crossing cycle;
        // - performs a dummy read from the provisional address;
        // - reads the value from the effective address;
        // - writes the old value back;
        // - then writes the resulting value.
        let _ = bus.read(indexed.provisional);

        indexed.effective
    }

    pub fn step(&mut self, bus: &mut CpuBus) -> Result<u8, CpuError> {
        // NMI is the highest priority interrupt, so it is checked first.
        if self.nmi_pending {
            self.service_nmi(bus);

            return Ok(NMI_CYCLES);
        }

        // Then, IRQ is checked. If the Interrupt Disable flag is set, IRQ is ignored.
        if self.irq_poll_pending {
            self.service_irq(bus);

            return Ok(IRQ_CYCLES);
        }

        let interrupt_disable_before = self.get_flag(FLAG_INTERRUPT_DISABLE);

        let opcode_address = self.pc;
        let opcode = self.fetch_byte(bus);

        let result = match opcode {
            OPCODE_BRK => {
                self.brk(bus);

                Ok(BRK_CYCLES)
            }

            OPCODE_NOP => Ok(NOP_CYCLES),

            OPCODE_LDA_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.lda(value);

                Ok(LDA_IMMEDIATE_CYCLES)
            }

            OPCODE_LDA_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.lda(value);

                Ok(LDA_ZERO_PAGE_CYCLES)
            }

            OPCODE_STA_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.sta(bus, address);

                Ok(STA_ZERO_PAGE_CYCLES)
            }

            OPCODE_LDA_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.lda(value);

                Ok(LDA_ABSOLUTE_CYCLES)
            }

            OPCODE_STA_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.sta(bus, address);

                Ok(STA_ABSOLUTE_CYCLES)
            }

            OPCODE_LDX_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.ldx(value);

                Ok(LDX_IMMEDIATE_CYCLES)
            }

            OPCODE_LDX_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.ldx(value);

                Ok(LDX_ZERO_PAGE_CYCLES)
            }

            OPCODE_LDY_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.ldy(value);

                Ok(LDY_IMMEDIATE_CYCLES)
            }

            OPCODE_LDY_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.ldy(value);

                Ok(LDY_ABSOLUTE_CYCLES)
            }

            OPCODE_LDY_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.ldy(value);

                Ok(LDY_ZERO_PAGE_CYCLES)
            }

            OPCODE_STX_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.stx(bus, address);

                Ok(STX_ABSOLUTE_CYCLES)
            }

            OPCODE_STX_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.stx(bus, address);

                Ok(STX_ZERO_PAGE_CYCLES)
            }

            OPCODE_STY_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.sty(bus, address);

                Ok(STY_ABSOLUTE_CYCLES)
            }

            OPCODE_STY_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.sty(bus, address);

                Ok(STY_ZERO_PAGE_CYCLES)
            }

            OPCODE_LDA_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.lda(value);

                Ok(LDA_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_STA_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                self.sta(bus, address);

                Ok(STA_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_LDA_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.lda(value);

                let cpu_cycles = LDA_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        LDA_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_STA_INDIRECT_INDEXED_Y => {
                let address = self.indirect_indexed_y_write_address(bus);

                self.sta(bus, address);

                Ok(STA_INDIRECT_INDEXED_Y_CYCLES)
            }

            OPCODE_LDA_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.lda(value);

                Ok(LDA_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_STA_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.sta(bus, address);

                Ok(STA_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_LDA_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.lda(value);

                let cpu_cycles = LDA_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        LDA_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_STA_ABSOLUTE_X => {
                let address = self.absolute_x_write_address(bus);

                self.sta(bus, address);

                Ok(STA_ABSOLUTE_X_CYCLES)
            }

            OPCODE_LDA_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.lda(value);

                let cpu_cycles = LDA_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        LDA_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_STA_ABSOLUTE_Y => {
                let address = self.absolute_y_write_address(bus);

                self.sta(bus, address);

                Ok(STA_ABSOLUTE_Y_CYCLES)
            }

            OPCODE_LDX_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.ldx(value);

                Ok(LDX_ABSOLUTE_CYCLES)
            }

            OPCODE_LDX_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.ldx(value);

                let cpu_cycles = LDX_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        LDX_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_LDX_ZERO_PAGE_Y => {
                let address = self.zero_page_y_address(bus);

                let value = bus.read(address);

                self.ldx(value);

                Ok(LDX_ZERO_PAGE_Y_CYCLES)
            }

            OPCODE_STX_ZERO_PAGE_Y => {
                let address = self.zero_page_y_address(bus);

                self.stx(bus, address);

                Ok(STX_ZERO_PAGE_Y_CYCLES)
            }

            OPCODE_LDY_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.ldy(value);

                Ok(LDY_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_STY_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.sty(bus, address);

                Ok(STY_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_LDY_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.ldy(value);

                let cpu_cycles = LDY_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        LDY_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_TAX => {
                self.tax();
                Ok(TAX_CYCLES)
            }

            OPCODE_TAY => {
                self.tay();
                Ok(TAY_CYCLES)
            }

            OPCODE_TXA => {
                self.txa();
                Ok(TXA_CYCLES)
            }

            OPCODE_TYA => {
                self.tya();
                Ok(TYA_CYCLES)
            }

            OPCODE_INX => {
                self.inx();
                Ok(INX_CYCLES)
            }

            OPCODE_INY => {
                self.iny();
                Ok(INY_CYCLES)
            }

            OPCODE_DEX => {
                self.dex();
                Ok(DEX_CYCLES)
            }

            OPCODE_DEY => {
                self.dey();
                Ok(DEY_CYCLES)
            }

            OPCODE_CMP_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.cmp(value);

                Ok(CMP_IMMEDIATE_CYCLES)
            }

            OPCODE_CMP_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                Ok(CMP_ZERO_PAGE_CYCLES)
            }

            OPCODE_CMP_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                Ok(CMP_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_CMP_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                Ok(CMP_ABSOLUTE_CYCLES)
            }

            OPCODE_CMP_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                let cpu_cycles = CMP_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        CMP_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_CMP_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                let cpu_cycles = CMP_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        CMP_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_CMP_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                Ok(CMP_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_CMP_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.cmp(value);

                let cpu_cycles = CMP_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        CMP_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_CPX_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.cpx(value);

                Ok(CPX_IMMEDIATE_CYCLES)
            }

            OPCODE_CPX_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.cpx(value);

                Ok(CPX_ZERO_PAGE_CYCLES)
            }

            OPCODE_CPX_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.cpx(value);

                Ok(CPX_ABSOLUTE_CYCLES)
            }

            OPCODE_CPY_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.cpy(value);

                Ok(CPY_IMMEDIATE_CYCLES)
            }

            OPCODE_CPY_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.cpy(value);

                Ok(CPY_ZERO_PAGE_CYCLES)
            }

            OPCODE_CPY_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.cpy(value);

                Ok(CPY_ABSOLUTE_CYCLES)
            }

            OPCODE_BNE => {
                let offset = self.relative_offset(bus);

                let condition = !self.get_flag(FLAG_ZERO);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BEQ => {
                let offset = self.relative_offset(bus);

                let condition = self.get_flag(FLAG_ZERO);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BCC => {
                let offset = self.relative_offset(bus);

                let condition = !self.get_flag(FLAG_CARRY);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BCS => {
                let offset = self.relative_offset(bus);

                let condition = self.get_flag(FLAG_CARRY);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BPL => {
                let offset = self.relative_offset(bus);

                let condition = !self.get_flag(FLAG_NEGATIVE);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BMI => {
                let offset = self.relative_offset(bus);

                let condition = self.get_flag(FLAG_NEGATIVE);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BVC => {
                let offset = self.relative_offset(bus);

                let condition = !self.get_flag(FLAG_OVERFLOW);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_BVS => {
                let offset = self.relative_offset(bus);

                let condition = self.get_flag(FLAG_OVERFLOW);

                Ok(self.branch_relative(bus, condition, offset))
            }

            OPCODE_JMP_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.jmp(address);

                Ok(JMP_ABSOLUTE_CYCLES)
            }

            OPCODE_JMP_INDIRECT => {
                let pointer = self.absolute_address(bus);

                let target = Self::read_u16_jmp_indirect(bus, pointer);

                self.jmp(target);

                Ok(JMP_INDIRECT_CYCLES)
            }

            OPCODE_JSR_ABSOLUTE => {
                let target = self.absolute_address(bus);

                self.jsr(bus, target);

                Ok(JSR_ABSOLUTE_CYCLES)
            }

            OPCODE_RTS => {
                self.rts(bus);

                Ok(RTS_CYCLES)
            }

            OPCODE_RTI => {
                self.rti(bus);

                Ok(RTI_CYCLES)
            }

            OPCODE_PHA => {
                self.pha(bus);

                Ok(PHA_CYCLES)
            }

            OPCODE_PLA => {
                self.pla(bus);

                Ok(PLA_CYCLES)
            }

            OPCODE_PHP => {
                self.php(bus);

                Ok(PHP_CYCLES)
            }

            OPCODE_PLP => {
                self.plp(bus);

                Ok(PLP_CYCLES)
            }

            OPCODE_TSX => {
                self.tsx();

                Ok(TSX_CYCLES)
            }

            OPCODE_TXS => {
                self.txs();

                Ok(TXS_CYCLES)
            }

            OPCODE_CLC => {
                self.clc();

                Ok(CLC_CYCLES)
            }

            OPCODE_SEC => {
                self.sec();

                Ok(SEC_CYCLES)
            }

            OPCODE_CLI => {
                self.cli();

                Ok(CLI_CYCLES)
            }

            OPCODE_SEI => {
                self.sei();

                Ok(SEI_CYCLES)
            }

            OPCODE_CLD => {
                // Because in NES games, the decimal mode is not used, so we can only use set_flag
                self.set_flag(FLAG_DECIMAL, false);

                Ok(CLD_CYCLES)
            }

            OPCODE_SED => {
                // Because in NES games, the decimal mode is not used, so we can only use set_flag
                self.set_flag(FLAG_DECIMAL, true);

                Ok(SED_CYCLES)
            }

            OPCODE_CLV => {
                self.set_flag(FLAG_OVERFLOW, false);

                Ok(CLV_CYCLES)
            }

            OPCODE_ADC_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.adc(value);

                Ok(ADC_IMMEDIATE_CYCLES)
            }

            OPCODE_ADC_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.adc(value);

                Ok(ADC_ZERO_PAGE_CYCLES)
            }

            OPCODE_ADC_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.adc(value);

                Ok(ADC_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_ADC_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.adc(value);

                Ok(ADC_ABSOLUTE_CYCLES)
            }

            OPCODE_ADC_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.adc(value);

                let cpu_cycles = ADC_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        ADC_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_ADC_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.adc(value);

                let cpu_cycles = ADC_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        ADC_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_ADC_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.adc(value);

                Ok(ADC_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_ADC_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.adc(value);

                let cpu_cycles = ADC_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        ADC_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_SBC_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.sbc(value);

                Ok(SBC_IMMEDIATE_CYCLES)
            }

            OPCODE_SBC_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                Ok(SBC_ZERO_PAGE_CYCLES)
            }

            OPCODE_SBC_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                Ok(SBC_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_SBC_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                Ok(SBC_ABSOLUTE_CYCLES)
            }

            OPCODE_SBC_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                let cpu_cycles = SBC_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        SBC_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_SBC_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                let cpu_cycles = SBC_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        SBC_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_SBC_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                Ok(SBC_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_SBC_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.sbc(value);

                let cpu_cycles = SBC_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        SBC_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_AND_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.and_accumulator(value);

                Ok(AND_IMMEDIATE_CYCLES)
            }

            OPCODE_AND_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                Ok(AND_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_AND_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                Ok(AND_ABSOLUTE_CYCLES)
            }

            OPCODE_AND_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                let cpu_cycles = AND_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        AND_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_AND_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                let cpu_cycles = AND_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        AND_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_AND_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                Ok(AND_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_AND_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                let cpu_cycles = AND_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        AND_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_AND_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.and_accumulator(value);

                Ok(AND_ZERO_PAGE_CYCLES)
            }

            OPCODE_ORA_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.ora(value);

                Ok(ORA_IMMEDIATE_CYCLES)
            }

            OPCODE_ORA_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.ora(value);

                Ok(ORA_ABSOLUTE_CYCLES)
            }

            OPCODE_ORA_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.ora(value);

                Ok(ORA_ZERO_PAGE_CYCLES)
            }

            OPCODE_ORA_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.ora(value);

                Ok(ORA_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_ORA_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.ora(value);

                let cpu_cycles = ORA_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        ORA_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_ORA_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.ora(value);

                let cpu_cycles = ORA_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        ORA_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_ORA_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.ora(value);

                Ok(ORA_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_ORA_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.ora(value);

                let cpu_cycles = ORA_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        ORA_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_EOR_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.eor(value);

                Ok(EOR_IMMEDIATE_CYCLES)
            }

            OPCODE_EOR_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                let value = bus.read(address);

                self.eor(value);

                Ok(EOR_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_EOR_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.eor(value);

                Ok(EOR_ABSOLUTE_CYCLES)
            }

            OPCODE_EOR_ABSOLUTE_X => {
                let (address, page_crossed) = self.absolute_x_read_address(bus);

                let value = bus.read(address);

                self.eor(value);

                let cpu_cycles = EOR_ABSOLUTE_X_BASE_CYCLES
                    + if page_crossed {
                        EOR_ABSOLUTE_X_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_EOR_ABSOLUTE_Y => {
                let (address, page_crossed) = self.absolute_y_read_address(bus);

                let value = bus.read(address);

                self.eor(value);

                let cpu_cycles = EOR_ABSOLUTE_Y_BASE_CYCLES
                    + if page_crossed {
                        EOR_ABSOLUTE_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_EOR_INDEXED_INDIRECT_X => {
                let address = self.indexed_indirect_x_address(bus);

                let value = bus.read(address);

                self.eor(value);

                Ok(EOR_INDEXED_INDIRECT_X_CYCLES)
            }

            OPCODE_EOR_INDIRECT_INDEXED_Y => {
                let (address, page_crossed) = self.indirect_indexed_y_read_address(bus);

                let value = bus.read(address);

                self.eor(value);

                let cpu_cycles = EOR_INDIRECT_INDEXED_Y_BASE_CYCLES
                    + if page_crossed {
                        EOR_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES
                    } else {
                        0
                    };

                Ok(cpu_cycles)
            }

            OPCODE_EOR_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.eor(value);

                Ok(EOR_ZERO_PAGE_CYCLES)
            }

            OPCODE_BIT_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                let value = bus.read(address);

                self.bit_test(value);

                Ok(BIT_ZERO_PAGE_CYCLES)
            }

            OPCODE_BIT_ABSOLUTE => {
                let address = self.absolute_address(bus);

                let value = bus.read(address);

                self.bit_test(value);

                Ok(BIT_ABSOLUTE_CYCLES)
            }

            OPCODE_ROL_ACCUMULATOR => {
                self.rol_accumulator();

                Ok(ROL_ACCUMULATOR_CYCLES)
            }

            OPCODE_ROR_ACCUMULATOR => {
                self.ror_accumulator();

                Ok(ROR_ACCUMULATOR_CYCLES)
            }

            OPCODE_ASL_ACCUMULATOR => {
                self.asl_accumulator();

                Ok(ASL_ACCUMULATOR_CYCLES)
            }

            OPCODE_LSR_ACCUMULATOR => {
                self.lsr_accumulator();

                Ok(LSR_ACCUMULATOR_CYCLES)
            }

            OPCODE_ASL_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::asl);

                Ok(ASL_ZERO_PAGE_CYCLES)
            }

            OPCODE_LSR_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::lsr);

                Ok(LSR_ZERO_PAGE_CYCLES)
            }

            OPCODE_ROL_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::rol);

                Ok(ROL_ZERO_PAGE_CYCLES)
            }

            OPCODE_ROR_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::ror);

                Ok(ROR_ZERO_PAGE_CYCLES)
            }

            OPCODE_ASL_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::asl);

                Ok(ASL_ABSOLUTE_CYCLES)
            }

            OPCODE_LSR_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::lsr);

                Ok(LSR_ABSOLUTE_CYCLES)
            }

            OPCODE_ROL_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::rol);

                Ok(ROL_ABSOLUTE_CYCLES)
            }

            OPCODE_ROR_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::ror);

                Ok(ROR_ABSOLUTE_CYCLES)
            }

            OPCODE_INC_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::increment);

                Ok(INC_ABSOLUTE_CYCLES)
            }

            OPCODE_DEC_ABSOLUTE => {
                let address = self.absolute_address(bus);

                self.read_modify_write(bus, address, Self::decrement);

                Ok(DEC_ABSOLUTE_CYCLES)
            }

            OPCODE_INC_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::increment);

                Ok(INC_ZERO_PAGE_CYCLES)
            }

            OPCODE_DEC_ZERO_PAGE => {
                let address = self.zero_page_address(bus);

                self.read_modify_write(bus, address, Self::decrement);

                Ok(DEC_ZERO_PAGE_CYCLES)
            }

            OPCODE_ASL_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::asl);

                Ok(ASL_ABSOLUTE_X_CYCLES)
            }

            OPCODE_LSR_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::lsr);

                Ok(LSR_ABSOLUTE_X_CYCLES)
            }

            OPCODE_ROL_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::rol);

                Ok(ROL_ABSOLUTE_X_CYCLES)
            }

            OPCODE_ROR_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::ror);

                Ok(ROR_ABSOLUTE_X_CYCLES)
            }

            OPCODE_INC_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::increment);

                Ok(INC_ABSOLUTE_X_CYCLES)
            }

            OPCODE_DEC_ABSOLUTE_X => {
                let address = self.absolute_x_rmw_address(bus);

                self.read_modify_write(bus, address, Self::decrement);

                Ok(DEC_ABSOLUTE_X_CYCLES)
            }

            OPCODE_ASL_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::asl);

                Ok(ASL_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_LSR_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::lsr);

                Ok(LSR_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_ROL_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::rol);

                Ok(ROL_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_ROR_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::ror);

                Ok(ROR_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_INC_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::increment);

                Ok(INC_ZERO_PAGE_X_CYCLES)
            }

            OPCODE_DEC_ZERO_PAGE_X => {
                let address = self.zero_page_x_address(bus);

                self.read_modify_write(bus, address, Self::decrement);

                Ok(DEC_ZERO_PAGE_X_CYCLES)
            }

            _ => {
                self.pc = opcode_address;

                Err(CpuError::UnsupportedOpcode {
                    opcode,
                    address: opcode_address,
                })
            }
        };
        if result.is_ok() {
            self.poll_irq_after_instruction(opcode, interrupt_disable_before);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bus::{BusAccess, CpuBus};
    use crate::cartridge::{
        CHR_ROM_BANK_SIZE, INES_HEADER_SIZE, PRG_ROM_BANK_SIZE, parse_cartridge,
    };

    fn install_test_vectors(
        prg_rom: &mut [u8],
        nmi_vector: u16,
        reset_vector: u16,
        irq_brk_vector: u16,
    ) {
        let length = prg_rom.len();

        assert!(length >= 6, "PRG ROM is too small for CPU vectors");

        let [nmi_low, nmi_high] = nmi_vector.to_le_bytes();
        let [reset_low, reset_high] = reset_vector.to_le_bytes();
        let [irq_low, irq_high] = irq_brk_vector.to_le_bytes();

        // $FFFA-$FFFB
        prg_rom[length - 6] = nmi_low;
        prg_rom[length - 5] = nmi_high;

        // $FFFC-$FFFD
        prg_rom[length - 4] = reset_low;
        prg_rom[length - 3] = reset_high;

        // $FFFE-$FFFF
        prg_rom[length - 2] = irq_low;
        prg_rom[length - 1] = irq_high;
    }

    fn build_nrom_16k_rom_with_reset_vector(reset_address: u16) -> Vec<u8> {
        let prg_banks = 1u8;

        let rom_size = INES_HEADER_SIZE + PRG_ROM_BANK_SIZE + CHR_ROM_BANK_SIZE;

        let mut rom = vec![0; rom_size];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;

        rom[4] = prg_banks;
        rom[5] = 1;

        let prg_start = INES_HEADER_SIZE;
        let prg_end = prg_start + PRG_ROM_BANK_SIZE;

        install_test_vectors(&mut rom[prg_start..prg_end], 0, reset_address, 0);

        rom
    }

    fn build_nrom_32k_rom_with_reset_vector(reset_address: u16) -> Vec<u8> {
        let prg_banks = 2u8;

        let rom_size = INES_HEADER_SIZE + 2 * PRG_ROM_BANK_SIZE + CHR_ROM_BANK_SIZE;

        let mut rom = vec![0; rom_size];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;

        rom[4] = prg_banks;
        rom[5] = 1;

        let prg_start = INES_HEADER_SIZE;
        let prg_end = prg_start + 2 * PRG_ROM_BANK_SIZE;

        install_test_vectors(&mut rom[prg_start..prg_end], 0, reset_address, 0);

        rom
    }

    fn build_16k_bus_for_cpu_test(reset_address: u16) -> CpuBus {
        let rom = build_nrom_16k_rom_with_reset_vector(reset_address);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        CpuBus::new(cartridge)
    }

    fn build_32k_bus_for_cpu_test(reset_address: u16) -> CpuBus {
        let rom = build_nrom_32k_rom_with_reset_vector(reset_address);

        let cartridge = parse_cartridge(&rom).expect("ROM test 32 KiB should be valid");

        CpuBus::new(cartridge)
    }

    #[test]
    fn cpu_have_stable_initial_state() {
        let cpu = Cpu::new();

        assert_eq!(cpu.a(), 0);
        assert_eq!(cpu.x(), 0);
        assert_eq!(cpu.y(), 0);

        assert_eq!(cpu.sp(), RESET_STACK_POINTER);
        assert_eq!(cpu.pc(), 0);
        assert_eq!(cpu.status(), RESET_STATUS);
    }

    #[test]
    fn can_read_status_flag() {
        let cpu = Cpu::new();

        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.get_flag(FLAG_UNUSED));

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn update_zero_and_negative_flags_based_on_value() {
        let mut cpu = Cpu::new();

        cpu.update_zero_and_negative_flags(0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.update_zero_and_negative_flags(0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.update_zero_and_negative_flags(0x7F);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn reset_read_reset_vector_from_16k_bus() {
        let reset_address = 0x8000;
        let mut bus = build_16k_bus_for_cpu_test(reset_address);

        let mut cpu = Cpu::new();
        cpu.reset(&mut bus);

        assert_eq!(cpu.pc(), reset_address);
    }

    #[test]
    fn reset_read_reset_vector_from_bus_32k() {
        let reset_address = 0xC000;
        let mut bus = build_32k_bus_for_cpu_test(reset_address);

        let mut cpu = Cpu::new();
        cpu.reset(&mut bus);

        assert_eq!(cpu.pc(), reset_address);
    }

    #[test]
    fn reset_vector_use_little_endian() {
        let mut bus = build_16k_bus_for_cpu_test(0xC123);

        let mut cpu = Cpu::new();
        cpu.reset(&mut bus);

        assert_eq!(cpu.pc(), 0xC123);
    }

    #[test]
    fn reset_handle_register_state() {
        let mut bus = build_16k_bus_for_cpu_test(0x8123);
        let mut cpu = Cpu::new();

        cpu.reset(&mut bus);

        assert_eq!(cpu.a(), 0);
        assert_eq!(cpu.x(), 0);
        assert_eq!(cpu.y(), 0);

        assert_eq!(cpu.sp(), RESET_STACK_POINTER);
        assert_eq!(cpu.status(), RESET_STATUS);
        assert_eq!(cpu.pc(), 0x8123);
    }

    fn build_cpu_with_program_and_irq_vector(program: &[u8], irq_vector: u16) -> (Cpu, CpuBus) {
        assert!(
            program.len() <= PRG_ROM_BANK_SIZE - 6,
            "test program should not overwrite CPU vector area"
        );

        let mut rom = build_nrom_16k_rom_with_reset_vector(0x8000);

        let program_start = INES_HEADER_SIZE;
        let program_end = program_start + program.len();

        rom[program_start..program_end].copy_from_slice(program);

        let prg_end = program_start + PRG_ROM_BANK_SIZE;

        install_test_vectors(&mut rom[program_start..prg_end], 0, 0x8000, irq_vector);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        let mut bus = CpuBus::new(cartridge);
        let mut cpu = Cpu::new();

        cpu.reset(&mut bus);

        (cpu, bus)
    }

    fn build_cpu_with_program_and_nmi_vector(program: &[u8], nmi_vector: u16) -> (Cpu, CpuBus) {
        assert!(
            program.len() <= PRG_ROM_BANK_SIZE - 6,
            "test program should not overwrite CPU vector area"
        );

        let mut rom = build_nrom_16k_rom_with_reset_vector(0x8000);

        let program_start = INES_HEADER_SIZE;
        let program_end = program_start + program.len();

        rom[program_start..program_end].copy_from_slice(program);

        let prg_end = program_start + PRG_ROM_BANK_SIZE;

        install_test_vectors(&mut rom[program_start..prg_end], nmi_vector, 0x8000, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        let mut bus = CpuBus::new(cartridge);
        let mut cpu = Cpu::new();

        cpu.reset(&mut bus);

        (cpu, bus)
    }

    fn build_cpu_with_program(program: &[u8]) -> (Cpu, CpuBus) {
        build_cpu_with_program_and_irq_vector(program, 0)
    }

    #[test]
    fn fetch_byte_and_u16_continue_program_counter() {
        let program = [0xAB, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let first_byte = cpu.fetch_byte(&mut bus);

        assert_eq!(first_byte, 0xAB);
        assert_eq!(cpu.pc(), 0x8001);

        let word = cpu.fetch_u16(&mut bus);

        assert_eq!(word, 0x1234);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn stack_push_write_then_decrement_sp() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        assert_eq!(cpu.sp(), 0xFD);

        cpu.stack_push(&mut bus, 0xAB);

        assert_eq!(bus.read(0x01FD), 0xAB);

        assert_eq!(cpu.sp(), 0xFC);
    }

    #[test]
    fn stack_use_lifo_order() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.stack_push(&mut bus, 0x11);
        cpu.stack_push(&mut bus, 0x22);

        assert_eq!(cpu.sp(), 0xFB);

        let first = cpu.stack_pop(&mut bus);
        let second = cpu.stack_pop(&mut bus);

        assert_eq!(first, 0x22);
        assert_eq!(second, 0x11);

        assert_eq!(cpu.sp(), RESET_STACK_POINTER);
    }

    #[test]
    fn stack_pointer_wrapping_boundary_u8() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.sp = 0x00;

        cpu.stack_push(&mut bus, 0x55);

        assert_eq!(bus.read(0x0100), 0x55);

        assert_eq!(cpu.sp(), 0xFF);

        let value = cpu.stack_pop(&mut bus);

        assert_eq!(value, 0x55);
        assert_eq!(cpu.sp(), 0x00);
    }

    #[test]
    fn nop_increments_program_counter_one_byte() {
        let program = [OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let a_before = cpu.a();
        let x_before = cpu.x();
        let y_before = cpu.y();
        let sp_before = cpu.sp();
        let status_before = cpu.status();

        let cpu_cycles = cpu.step(&mut bus).expect("NOP should be successful");

        assert_eq!(cpu_cycles, NOP_CYCLES);
        assert_eq!(cpu.pc(), 0x8001);

        assert_eq!(cpu.a(), a_before);
        assert_eq!(cpu.x(), x_before);
        assert_eq!(cpu.y(), y_before);
        assert_eq!(cpu.sp(), sp_before);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn can_run_several_nop_instructions_in_sequence() {
        let program = [OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));

        assert_eq!(cpu.pc(), 0x8001);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));

        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn opcode_that_not_implemented_returns_error() {
        let program = [0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let result = cpu.step(&mut bus);

        assert_eq!(
            result,
            Err(CpuError::UnsupportedOpcode {
                opcode: 0x02,
                address: 0x8000,
            })
        );

        assert_eq!(cpu.pc(), 0x8000);
    }

    #[test]
    fn nmi_is_serviced_before_the_next_opcode_is_matched() {
        // 0x02 is intentionally unsupported. If step() fetched and matched
        // this opcode before servicing NMI, it would return CpuError.
        let program = [0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.request_nmi();

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("NMI should be serviced before opcode dispatch");

        assert_eq!(cpu_cycles, NMI_CYCLES);
        assert!(!cpu.nmi_pending());
    }

    #[test]
    fn nmi_ignores_the_interrupt_disable_flag() {
        let program = [0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_INTERRUPT_DISABLE, true);
        cpu.request_nmi();

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("NMI should not be blocked by the I flag");

        assert_eq!(cpu_cycles, NMI_CYCLES);
        assert!(!cpu.nmi_pending());
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
    }

    #[test]
    fn irq_is_serviced_when_asserted_and_interrupts_are_enabled() {
        let program = [OPCODE_NOP, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);
        cpu.set_irq_line(true);

        let status_before = cpu.status();

        // IRQ is recognized by polling at the end of an instruction.
        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));
        assert!(cpu.irq_poll_pending());

        bus.clear_access_log();

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("IRQ should be serviced successfully");

        assert_eq!(cpu_cycles, IRQ_CYCLES);
        assert_eq!(cpu.pc(), 0x9000);
        assert_eq!(cpu.sp(), 0xFA);

        // The IRQ source controls the line, so servicing IRQ does not clear it.
        assert!(cpu.irq_line_asserted());

        // IRQ pushes the current PC and status with B = 0 and U = 1.
        assert_eq!(bus.read(0x01FD), 0x80);
        assert_eq!(bus.read(0x01FC), 0x01);
        assert_eq!(bus.read(0x01FB), status_before & !FLAG_BREAK | FLAG_UNUSED,);

        // The CPU sets I while fetching the interrupt vector.
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
    }

    #[test]
    fn irq_is_not_serviced_when_line_is_deasserted_or_i_is_set() {
        let program = [OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        // The line is asserted, but the I flag blocks IRQ.
        cpu.set_irq_line(true);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES),);
        assert_eq!(cpu.pc(), 0x8001);

        // Once the line is deasserted, clearing I must not create an IRQ.
        cpu.set_irq_line(false);
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES),);
        assert_eq!(cpu.pc(), 0x8002);
        assert!(!cpu.irq_line_asserted());
    }

    #[test]
    fn poll_irq_uses_the_current_line_and_i_flag() {
        let mut cpu = Cpu::new();

        cpu.set_irq_line(true);
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);
        cpu.poll_irq();
        assert!(cpu.irq_poll_pending());

        // A later poll must not cancel an IRQ that was already recognized.
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, true);
        cpu.poll_irq();
        assert!(cpu.irq_poll_pending());

        // Test a fresh CPU for the masked-I case.
        let mut cpu = Cpu::new();
        cpu.set_irq_line(true);
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, true);
        cpu.poll_irq();
        assert!(!cpu.irq_poll_pending());

        // Test a fresh CPU for the deasserted-line case.
        let mut cpu = Cpu::new();
        cpu.set_irq_line(false);
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);
        cpu.poll_irq();
        assert!(!cpu.irq_poll_pending());
    }

    #[test]
    fn cli_delays_irq_acceptance_by_one_instruction() {
        let program = [OPCODE_CLI, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        cpu.set_irq_line(true);

        // CLI still polls using the old I = 1.
        assert_eq!(cpu.step(&mut bus), Ok(CLI_CYCLES));
        assert_eq!(cpu.pc(), 0x8001);
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(!cpu.irq_poll_pending());

        // The instruction after CLI still executes.
        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
        assert!(cpu.irq_poll_pending());

        // IRQ is serviced at the following boundary.
        assert_eq!(cpu.step(&mut bus), Ok(IRQ_CYCLES));
        assert_eq!(cpu.pc(), 0x9000);
    }

    #[test]
    fn sei_can_accept_irq_using_the_old_clear_i_value() {
        let program = [OPCODE_SEI, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);
        cpu.set_irq_line(true);

        // SEI changes I to 1, but its poll still sees the old I = 0.
        assert_eq!(cpu.step(&mut bus), Ok(SEI_CYCLES));
        assert_eq!(cpu.pc(), 0x8001);
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.irq_poll_pending());

        // The pending IRQ has priority over the next opcode.
        assert_eq!(cpu.step(&mut bus), Ok(IRQ_CYCLES));
        assert_eq!(cpu.pc(), 0x9000);
    }

    #[test]
    fn plp_delays_irq_acceptance_when_it_restores_clear_i() {
        let program = [OPCODE_PLP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        cpu.stack_push(&mut bus, FLAG_UNUSED);
        cpu.set_irq_line(true);

        // PLP restores I = 0, but its poll still sees the old I = 1.
        assert_eq!(cpu.step(&mut bus), Ok(PLP_CYCLES));
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(!cpu.irq_poll_pending());

        // The next instruction is allowed to execute before IRQ is accepted.
        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));
        assert!(cpu.irq_poll_pending());

        assert_eq!(cpu.step(&mut bus), Ok(IRQ_CYCLES));
        assert_eq!(cpu.pc(), 0x9000);
    }

    #[test]
    fn rti_uses_restored_i_for_irq_polling_immediately() {
        let program = [OPCODE_RTI, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        // Arrange the stack as if RTI were returning from an interrupt.
        cpu.stack_push_u16(&mut bus, 0x8001);
        cpu.stack_push(&mut bus, FLAG_UNUSED);
        cpu.set_irq_line(true);

        assert_eq!(cpu.step(&mut bus), Ok(RTI_CYCLES));
        assert_eq!(cpu.pc(), 0x8001);
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        // RTI polls using the restored I = 0 immediately.
        assert!(cpu.irq_poll_pending());

        assert_eq!(cpu.step(&mut bus), Ok(IRQ_CYCLES));
        assert_eq!(cpu.pc(), 0x9000);
    }

    #[test]
    fn nmi_is_serviced_before_the_next_instruction() {
        let program = [
            // $8000: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8002: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program_and_nmi_vector(&program, 0x9000);

        // The first instruction completes normally.
        cpu.step(&mut bus).expect("First LDA should succeed");

        assert_eq!(cpu.a(), 0x11);
        assert_eq!(cpu.pc(), 0x8002);

        // NMI arrives after the first instruction.
        cpu.request_nmi();

        // The next step services the interrupt,
        // rather than executing LDA #$22.
        let cpu_cycles = cpu.step(&mut bus).expect("NMI should succeed");

        assert_eq!(cpu_cycles, NMI_CYCLES);
        assert_eq!(cpu.pc(), 0x9000);

        // LDA #$22 has not executed yet.
        assert_eq!(cpu.a(), 0x11);

        // The return PC on the stack is $8002.
        assert_eq!(bus.read(0x01FD), 0x80);
        assert_eq!(bus.read(0x01FC), 0x02);
    }

    #[test]
    fn unsupported_opcode_error_has_display_message() {
        let error = CpuError::UnsupportedOpcode {
            opcode: 0x69,
            address: 0xC012,
        };

        assert_eq!(
            error.to_string(),
            "opcode $69 in address $C012 not implemented yet"
        );
    }

    #[test]
    fn lda_load_value_into_accumulator() {
        let mut cpu = Cpu::new();

        cpu.lda(0x42);

        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn lda_enables_zero_flag_for_zero() {
        let mut cpu = Cpu::new();

        cpu.lda(0x00);

        assert_eq!(cpu.a(), 0x00);

        assert!(cpu.get_flag(FLAG_ZERO));

        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_with_program_enables_zero_flag_for_zero() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x00];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cpu_cycles, LDA_IMMEDIATE_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.a(), 0x00);

        assert!(cpu.get_flag(FLAG_ZERO));

        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_enables_negative_flag_for_negative_values() {
        let mut cpu = Cpu::new();

        cpu.lda(0x80);

        assert_eq!(cpu.a(), 0x80);

        assert!(!cpu.get_flag(FLAG_ZERO));

        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_with_program_enables_negative_flag_for_negative_values() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x80];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cpu_cycles, LDA_IMMEDIATE_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.a(), 0x80);

        assert!(!cpu.get_flag(FLAG_ZERO));

        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_updates_flags_for_values() {
        let mut cpu = Cpu::new();

        cpu.lda(0x00);

        assert!(cpu.get_flag(FLAG_ZERO));

        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.lda(0x80);

        assert!(!cpu.get_flag(FLAG_ZERO));

        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.lda(0x7F);

        assert!(!cpu.get_flag(FLAG_ZERO));

        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_immediate_run_through_step() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cpu_cycles, LDA_IMMEDIATE_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn lda_only_updates_zero_and_negative_flags() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x00];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.status |= FLAG_CARRY | FLAG_DECIMAL | FLAG_OVERFLOW;

        let preserved_mask = !(FLAG_ZERO | FLAG_NEGATIVE);

        let status_before = cpu.status() & preserved_mask;

        cpu.step(&mut bus)
            .expect("LDA immediate should be successful");

        let status_after = cpu.status() & preserved_mask;

        assert_eq!(status_after, status_before);

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_and_nop_can_run_in_sequence() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x2A,
            OPCODE_NOP,
            OPCODE_LDA_IMMEDIATE,
            0x80,
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x2A);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));

        assert_eq!(cpu.a(), 0x2A);
        assert_eq!(cpu.pc(), 0x8003);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert_eq!(cpu.pc(), 0x8005);

        assert_eq!(cpu.step(&mut bus), Ok(NOP_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert_eq!(cpu.pc(), 0x8006);
    }

    #[test]
    fn lda_updates_flags_every_time() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_IMMEDIATE,
            0x80,
            OPCODE_LDA_IMMEDIATE,
            0x01,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus).expect("First LDA should be successful");

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8002);

        cpu.step(&mut bus).expect("Second LDA should be successful");

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8004);

        cpu.step(&mut bus).expect("Third LDA should be successful");

        assert_eq!(cpu.a(), 0x01);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8006);
    }

    #[test]
    fn zero_page_address_uses_one_byte_operand() {
        let program = [0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let address = cpu.zero_page_address(&mut bus);

        assert_eq!(address, 0x0010);
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn zero_page_address_not_exceeding_00ff() {
        let program = [0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let address = cpu.zero_page_address(&mut bus);

        assert_eq!(address, 0x00FF);
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn sta_store_accumulator_to_memory() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.lda(0x42);

        cpu.sta(&mut bus, 0x0010);

        assert_eq!(bus.read(0x0010), 0x42);

        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn lda_zero_page_read_value_from_ram() {
        let program = [OPCODE_LDA_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0x42);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDA zero page should be successful");

        assert_eq!(cpu_cycles, LDA_ZERO_PAGE_CYCLES);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn lda_zero_page_updates_zero_flag() {
        let program = [OPCODE_LDA_ZERO_PAGE, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0020, 0x00);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ZERO_PAGE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_zero_page_updates_negative_flag() {
        let program = [OPCODE_LDA_ZERO_PAGE, 0xFE];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x00FE, 0x80);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ZERO_PAGE_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn sta_zero_page_writes_accumulator_to_ram() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42, OPCODE_STA_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(STA_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0x42);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn sta_zero_page_not_change_flag_status() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x80, OPCODE_STA_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus)
            .expect("LDA immediate should be successful");

        assert!(cpu.get_flag(FLAG_NEGATIVE));

        let status_before = cpu.status();

        cpu.step(&mut bus)
            .expect("STA zero page should be successful");

        let status_after = cpu.status();

        assert_eq!(status_after, status_before);

        assert_eq!(bus.read(0x0010), 0x80);
    }

    #[test]
    fn store_and_load_value_from_zero_page() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x42,
            OPCODE_STA_ZERO_PAGE,
            0x10,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_ZERO_PAGE,
            0x10,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$42
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        // STA $10
        assert_eq!(cpu.step(&mut bus), Ok(STA_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0x42);

        assert_eq!(cpu.pc(), 0x8004);

        // LDA #$00
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8006);

        // LDA $10
        assert_eq!(cpu.step(&mut bus), Ok(LDA_ZERO_PAGE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8008);
    }

    #[test]
    fn sta_and_lda_works_on_initial_zero_page() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x11,
            OPCODE_STA_ZERO_PAGE,
            0x00,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_ZERO_PAGE,
            0x00,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("instruction should be successful");
        }

        assert_eq!(bus.read(0x0000), 0x11);

        assert_eq!(cpu.a(), 0x11);
    }

    #[test]
    fn sta_and_lda_works_on_final_zero_page() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x77,
            OPCODE_STA_ZERO_PAGE,
            0xFF,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_ZERO_PAGE,
            0xFF,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("instruction should be successful");
        }

        assert_eq!(bus.read(0x00FF), 0x77);

        assert_eq!(cpu.a(), 0x77);
    }

    #[test]
    fn sta_zero_page_also_visible_through_mirror_ram() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x5A, OPCODE_STA_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus)
            .expect("LDA immediate should be successful");

        cpu.step(&mut bus)
            .expect("STA zero page should be successful");

        assert_eq!(bus.read(0x0010), 0x5A);
        assert_eq!(bus.read(0x0810), 0x5A);
        assert_eq!(bus.read(0x1010), 0x5A);
        assert_eq!(bus.read(0x1810), 0x5A);
    }

    #[test]
    fn sta_indirect_indexed_y_writes_without_page_crossing() {
        let program = [OPCODE_STA_INDIRECT_INDEXED_Y, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.y = 5;
        bus.write(0x0020, 0x34);
        bus.write(0x0021, 0x12);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_INDIRECT_INDEXED_Y_CYCLES));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_INDIRECT_INDEXED_Y),
                (0x8001, 0x20),
                (0x0020, 0x34),
                (0x0021, 0x12),
                (0x1239, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1239, 0x42)]);
        assert_eq!(bus.read(0x1239), 0x42);
    }

    #[test]
    fn sta_indirect_indexed_y_writes_after_page_crossing() {
        let program = [OPCODE_STA_INDIRECT_INDEXED_Y, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.y = 1;
        bus.write(0x0020, 0xFF);
        bus.write(0x0021, 0x12);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_INDIRECT_INDEXED_Y_CYCLES));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_INDIRECT_INDEXED_Y),
                (0x8001, 0x20),
                (0x0020, 0xFF),
                (0x0021, 0x12),
                (0x1200, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x42)]);
        assert_eq!(bus.read(0x1300), 0x42);
    }

    #[test]
    fn lda_indirect_indexed_y_uses_five_cycles_without_page_crossing() {
        let program = [OPCODE_LDA_INDIRECT_INDEXED_Y, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 5;
        bus.write(0x0020, 0x34);
        bus.write(0x0021, 0x12);
        bus.write(0x1239, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_INDIRECT_INDEXED_Y_BASE_CYCLES));
        assert_eq!(cpu.a(), 0x42);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_INDIRECT_INDEXED_Y),
                (0x8001, 0x20),
                (0x0020, 0x34),
                (0x0021, 0x12),
                (0x1239, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn lda_indirect_indexed_y_uses_extra_cycle_on_page_crossing() {
        let program = [OPCODE_LDA_INDIRECT_INDEXED_Y, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 1;
        bus.write(0x0020, 0xFF);
        bus.write(0x0021, 0x12);
        bus.write(0x1200, 0x11);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(LDA_INDIRECT_INDEXED_Y_BASE_CYCLES + LDA_INDIRECT_INDEXED_Y_PAGE_CROSS_CYCLES)
        );
        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_INDIRECT_INDEXED_Y),
                (0x8001, 0x20),
                (0x0020, 0xFF),
                (0x0021, 0x12),
                (0x1200, 0x11),
                (0x1300, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn sta_indexed_indirect_x_writes_pointer_target() {
        let program = [OPCODE_STA_INDEXED_INDIRECT_X, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.x = 4;

        bus.write(0x0024, 0x00);
        bus.write(0x0025, 0x02);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_INDEXED_INDIRECT_X_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_INDEXED_INDIRECT_X),
                (0x8001, 0x20),
                (0x0020, 0x00),
                (0x0024, 0x00),
                (0x0025, 0x02),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0200, 0x42)]);
        assert_eq!(bus.read(0x0200), 0x42);
    }

    #[test]
    fn lda_indexed_indirect_x_reads_pointer_and_data_address() {
        let program = [OPCODE_LDA_INDEXED_INDIRECT_X, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 4;

        // The operand $20 plus X points to the zero-page pointer at $24/$25.
        bus.write(0x0024, 0x00);
        bus.write(0x0025, 0x02);
        bus.write(0x0200, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_INDEXED_INDIRECT_X_CYCLES));
        assert_eq!(cpu.a(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_INDEXED_INDIRECT_X),
                (0x8001, 0x20),
                (0x0020, 0x00),
                (0x0024, 0x00),
                (0x0025, 0x02),
                (0x0200, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn lda_zero_page_x_reads_wrapped_effective_address() {
        let program = [OPCODE_LDA_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x00FF, 0x11);
        bus.write(0x0000, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ZERO_PAGE_X_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0x11),
                (0x0000, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn sta_zero_page_x_writes_wrapped_effective_address() {
        let program = [OPCODE_STA_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.x = 1;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_ZERO_PAGE_X_CYCLES));

        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x42)]);
        assert_eq!(bus.read(0x0000), 0x42);
    }

    #[test]
    fn lda_zero_page_x_with_zero_index_still_performs_dummy_read() {
        let program = [OPCODE_LDA_ZERO_PAGE_X, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 0;
        bus.write(0x0010, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ZERO_PAGE_X_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ZERO_PAGE_X),
                (0x8001, 0x10),
                (0x0010, 0x42),
                (0x0010, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn sta_zero_page_x_with_zero_index_still_performs_dummy_read() {
        let program = [OPCODE_STA_ZERO_PAGE_X, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.x = 0;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_ZERO_PAGE_X),
                (0x8001, 0x10),
                (0x0010, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0010, 0x42)]);
        assert_eq!(bus.read(0x0010), 0x42);
    }

    #[test]
    fn sta_absolute_x_writes_effective_address_without_page_crossing() {
        let program = [OPCODE_STA_ABSOLUTE_X, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.x = 5;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_ABSOLUTE_X_CYCLES));

        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_ABSOLUTE_X),
                (0x8001, 0x34),
                (0x8002, 0x12),
                (0x1239, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1239, 0x42)]);
        assert_eq!(bus.read(0x1239), 0x42);
    }

    #[test]
    fn sta_absolute_x_writes_effective_address_after_page_crossing() {
        let program = [OPCODE_STA_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.x = 1;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_ABSOLUTE_X_CYCLES));

        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x42)]);
        assert_eq!(bus.read(0x1300), 0x42);
    }

    #[test]
    fn lda_absolute_x_uses_four_cycles_without_page_crossing() {
        let program = [OPCODE_LDA_ABSOLUTE_X, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 5;
        bus.write(0x1239, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ABSOLUTE_X_BASE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ABSOLUTE_X),
                (0x8001, 0x34),
                (0x8002, 0x12),
                (0x1239, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn lda_absolute_x_uses_extra_cycle_and_provisional_read_on_page_crossing() {
        let program = [OPCODE_LDA_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x1200, 0x11);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(LDA_ABSOLUTE_X_BASE_CYCLES + LDA_ABSOLUTE_X_PAGE_CROSS_CYCLES)
        );

        assert_eq!(cpu.a(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x11),
                (0x1300, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn lda_absolute_y_uses_four_cycles_without_page_crossing() {
        let program = [OPCODE_LDA_ABSOLUTE_Y, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 5;
        bus.write(0x1239, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ABSOLUTE_Y_BASE_CYCLES));
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ABSOLUTE_Y),
                (0x8001, 0x34),
                (0x8002, 0x12),
                (0x1239, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn lda_absolute_y_uses_extra_cycle_on_page_crossing() {
        let program = [OPCODE_LDA_ABSOLUTE_Y, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 1;
        bus.write(0x1200, 0x11);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(LDA_ABSOLUTE_Y_BASE_CYCLES + LDA_ABSOLUTE_Y_PAGE_CROSS_CYCLES)
        );
        assert_eq!(cpu.a(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDA_ABSOLUTE_Y),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x11),
                (0x1300, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn sta_absolute_y_writes_effective_address_after_page_crossing() {
        let program = [OPCODE_STA_ABSOLUTE_Y, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        cpu.y = 1;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STA_ABSOLUTE_Y_CYCLES));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STA_ABSOLUTE_Y),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x42)]);
        assert_eq!(bus.read(0x1300), 0x42);
    }

    #[test]
    fn ldx_absolute_y_uses_four_cycles_without_page_crossing() {
        let program = [OPCODE_LDX_ABSOLUTE_Y, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 5;
        bus.write(0x1239, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDX_ABSOLUTE_Y_BASE_CYCLES));
        assert_eq!(cpu.x(), 0x42);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDX_ABSOLUTE_Y),
                (0x8001, 0x34),
                (0x8002, 0x12),
                (0x1239, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn ldx_absolute_y_uses_extra_cycle_on_page_crossing() {
        let program = [OPCODE_LDX_ABSOLUTE_Y, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 1;
        bus.write(0x1200, 0x11);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(LDX_ABSOLUTE_Y_BASE_CYCLES + LDX_ABSOLUTE_Y_PAGE_CROSS_CYCLES)
        );
        assert_eq!(cpu.x(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDX_ABSOLUTE_Y),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x11),
                (0x1300, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn ldx_zero_page_y_reads_wrapped_effective_address() {
        let program = [OPCODE_LDX_ZERO_PAGE_Y, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 1;
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDX_ZERO_PAGE_Y_CYCLES));
        assert_eq!(cpu.x(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDX_ZERO_PAGE_Y),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn stx_zero_page_y_writes_wrapped_effective_address() {
        let program = [OPCODE_STX_ZERO_PAGE_Y, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 0x42;
        cpu.y = 1;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STX_ZERO_PAGE_Y_CYCLES));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STX_ZERO_PAGE_Y),
                (0x8001, 0xFF),
                (0x00FF, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x42)]);
        assert_eq!(bus.read(0x0000), 0x42);
    }

    #[test]
    fn ldy_zero_page_x_reads_wrapped_effective_address() {
        let program = [OPCODE_LDY_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDY_ZERO_PAGE_X_CYCLES));
        assert_eq!(cpu.y(), 0x42);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDY_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn sty_zero_page_x_writes_wrapped_effective_address() {
        let program = [OPCODE_STY_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.y = 0x42;
        cpu.x = 1;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(STY_ZERO_PAGE_X_CYCLES));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_STY_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x42)]);
        assert_eq!(bus.read(0x0000), 0x42);
    }

    #[test]
    fn ldy_absolute_x_uses_four_cycles_without_page_crossing() {
        let program = [OPCODE_LDY_ABSOLUTE_X, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 5;
        bus.write(0x1239, 0x42);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LDY_ABSOLUTE_X_BASE_CYCLES));
        assert_eq!(cpu.y(), 0x42);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDY_ABSOLUTE_X),
                (0x8001, 0x34),
                (0x8002, 0x12),
                (0x1239, 0x42),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn ldy_absolute_x_uses_extra_cycle_on_page_crossing() {
        let program = [OPCODE_LDY_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x1200, 0x11);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(LDY_ABSOLUTE_X_BASE_CYCLES + LDY_ABSOLUTE_X_PAGE_CROSS_CYCLES)
        );
        assert_eq!(cpu.y(), 0x80);
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LDY_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0x11),
                (0x1300, 0x80),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn asl_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_ASL_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x81);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ASL_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ASL_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x81),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x81), (0x0000, 0x02),]);
        assert_eq!(bus.read(0x0000), 0x02);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lsr_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_LSR_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x03);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LSR_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LSR_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x03),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x03), (0x0000, 0x01),]);
        assert_eq!(bus.read(0x0000), 0x01);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn rol_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_ROL_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ROL_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x80),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x80), (0x0000, 0x01),]);
        assert_eq!(bus.read(0x0000), 0x01);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ror_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_ROR_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x01);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ROR_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x01),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x01), (0x0000, 0x80),]);
        assert_eq!(bus.read(0x0000), 0x80);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn inc_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_INC_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0xFF);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(INC_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_INC_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0xFF),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0xFF), (0x0000, 0x00),]);
        assert_eq!(bus.read(0x0000), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn dec_zero_page_x_performs_wrapped_read_modify_write() {
        let program = [OPCODE_DEC_ZERO_PAGE_X, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);
        bus.write(0x00FF, 0xAA);
        bus.write(0x0000, 0x00);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(DEC_ZERO_PAGE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_DEC_ZERO_PAGE_X),
                (0x8001, 0xFF),
                (0x00FF, 0xAA),
                (0x0000, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x0000, 0x00), (0x0000, 0xFF),]);
        assert_eq!(bus.read(0x0000), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn zero_page_x_can_copy_array_with_loop() {
        let program = [
            // $8000: LDX #$00
            OPCODE_LDX_IMMEDIATE,
            0x00,
            // $8002: LDA $10,X
            OPCODE_LDA_ZERO_PAGE_X,
            0x10,
            // $8004: STA $20,X
            OPCODE_STA_ZERO_PAGE_X,
            0x20,
            // $8006: INX
            OPCODE_INX,
            // $8007: CPX #$04
            OPCODE_CPX_IMMEDIATE,
            0x04,
            // $8009: BNE $8002
            OPCODE_BNE,
            0xF7,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let source = [0x11, 0x22, 0x33, 0x44];

        for (offset, value) in source.into_iter().enumerate() {
            bus.write(0x0010 + offset as u16, value);
        }

        let target_pc = 0x800B;
        let maximum_steps = 32;
        let mut executed_steps = 0;

        while cpu.pc() != target_pc && executed_steps < maximum_steps {
            cpu.step(&mut bus).expect("Copy loop should be successful");

            executed_steps += 1;
        }

        assert_eq!(
            cpu.pc(),
            target_pc,
            "Copy loop did not complete before instruction limit"
        );

        assert_eq!(cpu.x(), 0x04);

        assert_eq!(bus.read(0x0020), 0x11);
        assert_eq!(bus.read(0x0021), 0x22);
        assert_eq!(bus.read(0x0022), 0x33);
        assert_eq!(bus.read(0x0023), 0x44);

        // 1 LDX + 4 × 5 loop instruction.
        assert_eq!(executed_steps, 21);
    }

    #[test]
    fn absolute_address_reads_two_bytes_little_endian() {
        let program = [0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.pc(), 0x8000);

        let address = cpu.absolute_address(&mut bus);

        assert_eq!(address, 0x0200);
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn lda_absolute_reads_value_from_ram() {
        let program = [OPCODE_LDA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0200, 0x42);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDA absolute should be successful");

        assert_eq!(cpu_cycles, LDA_ABSOLUTE_CYCLES);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn lda_absolute_updates_zero_flag() {
        let program = [OPCODE_LDA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0200, 0x00);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ABSOLUTE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn lda_absolute_updates_negative_flag() {
        let program = [OPCODE_LDA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0200, 0x80);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_ABSOLUTE_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn sta_absolute_writes_accumulator_to_ram() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42, OPCODE_STA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(STA_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x0200), 0x42);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8005);
    }

    #[test]
    fn sta_absolute_does_not_change_status_flag() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x80, OPCODE_STA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus)
            .expect("LDA immediate should be successful");

        assert!(cpu.get_flag(FLAG_NEGATIVE));

        let status_before = cpu.status();

        cpu.step(&mut bus)
            .expect("STA absolute should be successful");

        assert_eq!(cpu.status(), status_before);

        assert_eq!(bus.read(0x0200), 0x80);
    }

    #[test]
    fn store_and_load_value_from_absolute() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x42,
            OPCODE_STA_ABSOLUTE,
            0x00,
            0x02,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_ABSOLUTE,
            0x00,
            0x02,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$42
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        // STA $0200
        assert_eq!(cpu.step(&mut bus), Ok(STA_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x0200), 0x42);
        assert_eq!(cpu.pc(), 0x8005);

        // LDA #$00
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8007);

        // LDA $0200
        assert_eq!(cpu.step(&mut bus), Ok(LDA_ABSOLUTE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x800A);
    }

    #[test]
    fn lda_absolute_not_reverse_address_bytes() {
        let program = [OPCODE_LDA_ABSOLUTE, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0002, 0x11);
        bus.write(0x0200, 0x77);

        cpu.step(&mut bus)
            .expect("LDA absolute should be successful");

        assert_eq!(cpu.a(), 0x77);
    }

    #[test]
    fn sta_absolute_can_write_through_mirror_ram() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x5A, OPCODE_STA_ABSOLUTE, 0x00, 0x0A];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus)
            .expect("LDA immediate should be successful");

        cpu.step(&mut bus)
            .expect("STA absolute should be successful");

        assert_eq!(bus.read(0x0200), 0x5A);
        assert_eq!(bus.read(0x0A00), 0x5A);
        assert_eq!(bus.read(0x1200), 0x5A);
        assert_eq!(bus.read(0x1A00), 0x5A);
    }

    #[test]
    fn test_lda_and_sta_absolute_works_on_final_physical_ram() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0xCC,
            OPCODE_STA_ABSOLUTE,
            0xFF,
            0x07,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_LDA_ABSOLUTE,
            0xFF,
            0x07,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("instruction should be successful");
        }

        assert_eq!(bus.read(0x07FF), 0xCC);
        assert_eq!(cpu.a(), 0xCC);
    }

    #[test]
    fn ldx_loads_value_into_register_x() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x42);

        assert_eq!(cpu.x(), 0x42);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldx_updates_zero_flag() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x00);

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldx_updates_negative_flag() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x80);

        assert_eq!(cpu.x(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldy_loads_value_into_register_y() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x42);

        assert_eq!(cpu.y(), 0x42);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldy_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x00);

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldy(0x80);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldy(0x01);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldx_immediate_run_through_step() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x42];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDX immediate should be successful");

        assert_eq!(cpu_cycles, LDX_IMMEDIATE_CYCLES);

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldx_immediate_enables_zero_flag_if_value_is_zero() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x00];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldx_immediate_updates_negative_flag() {
        let program = [OPCODE_LDX_IMMEDIATE, 0xFF];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));

        assert_eq!(cpu.x(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldy_immediate_run_through_step() {
        let program = [OPCODE_LDY_IMMEDIATE, 0x42];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("LDY immediate should be successful");

        assert_eq!(cpu_cycles, LDY_IMMEDIATE_CYCLES);

        assert_eq!(cpu.y(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn ldy_immediate_updates_negative_flag() {
        let program = [OPCODE_LDY_IMMEDIATE, 0x80];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDY_IMMEDIATE_CYCLES));

        assert_eq!(cpu.y(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tax_copy_accumulator_to_x() {
        let mut cpu = Cpu::new();

        cpu.lda(0x42);
        cpu.tax();

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.x(), 0x42);
    }

    #[test]
    fn tay_copy_accumulator_to_y() {
        let mut cpu = Cpu::new();

        cpu.lda(0x42);
        cpu.tay();

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.y(), 0x42);
    }

    #[test]
    fn txa_copy_x_to_accumulator() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x42);
        cpu.txa();

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn tya_copy_y_to_accumulator() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x42);
        cpu.tya();

        assert_eq!(cpu.y(), 0x42);
        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn tax_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.lda(0x00);
        cpu.tax();

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.lda(0x80);
        cpu.tax();

        assert_eq!(cpu.x(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tay_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.lda(0x00);
        cpu.tay();

        assert_eq!(cpu.y(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.lda(0x80);
        cpu.tay();

        assert_eq!(cpu.y(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn txa_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x00);
        cpu.txa();

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldx(0x80);
        cpu.txa();

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tya_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x00);
        cpu.tya();

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldy(0x80);
        cpu.tya();

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tax_run_through_step() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42, OPCODE_TAX];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(TAX_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn tay_run_through_step() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42, OPCODE_TAY];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(TAY_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.y(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn txa_run_through_step() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x42, OPCODE_TXA];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(TXA_CYCLES));

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn tya_run_through_step() {
        let program = [OPCODE_LDY_IMMEDIATE, 0x42, OPCODE_TYA];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDY_IMMEDIATE_CYCLES));

        assert_eq!(cpu.y(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(TYA_CYCLES));

        assert_eq!(cpu.y(), 0x42);
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn value_can_be_moved_between_a_x_and_y() {
        let program = [
            // A = $42
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // X = A
            OPCODE_TAX,
            // A = $00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // A = X
            OPCODE_TXA,
            // Y = A
            OPCODE_TAY,
            // A = $00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // A = Y
            OPCODE_TYA,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$42
        cpu.step(&mut bus).expect("First LDA should be successful");

        assert_eq!(cpu.a(), 0x42);

        // TAX
        cpu.step(&mut bus).expect("TAX should be successful");

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.a(), 0x42);

        // LDA #$00
        cpu.step(&mut bus).expect("Second LDA should be successful");

        assert_eq!(cpu.a(), 0x00);
        assert_eq!(cpu.x(), 0x42);

        // TXA
        cpu.step(&mut bus).expect("TXA should be successful");

        assert_eq!(cpu.a(), 0x42);

        // TAY
        cpu.step(&mut bus).expect("TAY should be successful");

        assert_eq!(cpu.y(), 0x42);

        // LDA #$00
        cpu.step(&mut bus).expect("Third LDA should be successful");

        assert_eq!(cpu.a(), 0x00);
        assert_eq!(cpu.y(), 0x42);

        // TYA
        cpu.step(&mut bus).expect("TYA should be successful");

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.y(), 0x42);
    }

    #[test]
    fn transfer_program_uses_expected_cycles() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x42,
            OPCODE_TAX,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_TXA,
            OPCODE_TAY,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_TYA,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..7 {
            let cpu_cycles = cpu
                .step(&mut bus)
                .expect("instruction should be successful");

            total_cpu_cycles += u32::from(cpu_cycles);
        }

        assert_eq!(total_cpu_cycles, 14);
        assert_eq!(cpu.pc(), 0x800A);
    }

    #[test]
    fn load_and_transfer_only_changes_zero_and_negative() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x00, OPCODE_TXA];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.status |= FLAG_CARRY | FLAG_DECIMAL | FLAG_OVERFLOW;

        let preserved_mask = !(FLAG_ZERO | FLAG_NEGATIVE);

        let before = cpu.status() & preserved_mask;

        cpu.step(&mut bus)
            .expect("LDX immediate should be successful");

        cpu.step(&mut bus).expect("TXA should be successful");

        let after = cpu.status() & preserved_mask;

        assert_eq!(after, before);

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn inx_increments_register_x_by_one() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x41);
        cpu.inx();

        assert_eq!(cpu.x(), 0x42);
    }

    #[test]
    fn inx_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x7F);
        cpu.inx();

        assert_eq!(cpu.x(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldx(0xFF);
        cpu.inx();

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn iny_increments_register_y_by_one() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x41);
        cpu.iny();

        assert_eq!(cpu.y(), 0x42);
    }

    #[test]
    fn iny_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x7F);
        cpu.iny();

        assert_eq!(cpu.y(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldy(0xFF);
        cpu.iny();

        assert_eq!(cpu.y(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn dex_decrements_register_x_by_one() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x42);
        cpu.dex();

        assert_eq!(cpu.x(), 0x41);
    }

    #[test]
    fn dex_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x00);
        cpu.dex();

        assert_eq!(cpu.x(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldx(0x01);
        cpu.dex();

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn dey_decrements_register_y_by_one() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x42);
        cpu.dey();

        assert_eq!(cpu.y(), 0x41);
    }

    #[test]
    fn dey_updates_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x00);
        cpu.dey();

        assert_eq!(cpu.y(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        cpu.ldy(0x01);
        cpu.dey();

        assert_eq!(cpu.y(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn iny_wraps_from_ff_to_zero() {
        let mut cpu = Cpu::new();

        cpu.ldy(0xFF);
        cpu.iny();

        assert_eq!(cpu.y(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn dex_wraps_from_zero_to_ff() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x00);
        cpu.dex();

        assert_eq!(cpu.x(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn dey_wraps_from_zero_to_ff() {
        let mut cpu = Cpu::new();

        cpu.ldy(0x00);
        cpu.dey();

        assert_eq!(cpu.y(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn adc_sets_carry_without_signed_overflow() {
        let program = [OPCODE_ADC_IMMEDIATE, 0x01];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0xFF;
        cpu.clc();

        assert_eq!(cpu.step(&mut bus), Ok(ADC_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_ZERO));
    }

    #[test]
    fn adc_carry_in_can_cause_signed_overflow() {
        let mut cpu = Cpu::new();

        cpu.lda(0x7F);
        cpu.sec();

        cpu.adc(0x00);

        assert_eq!(cpu.a(), 0x80);

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn adc_sets_signed_overflow_without_carry() {
        let program = [OPCODE_ADC_IMMEDIATE, 0x01];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x7F;
        cpu.clc();

        assert_eq!(cpu.step(&mut bus), Ok(ADC_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn nes_adc_ignores_decimal_mode() {
        let mut cpu = Cpu::new();

        cpu.status |= FLAG_DECIMAL;

        cpu.lda(0x09);
        cpu.clc();

        cpu.adc(0x01);

        assert_eq!(cpu.a(), 0x0A);

        assert!(cpu.get_flag(FLAG_DECIMAL));
    }

    #[test]
    fn nes_sbc_ignores_decimal_mode() {
        let mut cpu = Cpu::new();

        cpu.status |= FLAG_DECIMAL;

        cpu.lda(0x10);
        cpu.sec();

        cpu.sbc(0x01);

        assert_eq!(cpu.a(), 0x0F);

        assert!(cpu.get_flag(FLAG_DECIMAL));
    }

    #[test]
    fn adc_can_set_carry_and_signed_overflow_together() {
        let program = [OPCODE_ADC_IMMEDIATE, 0x90];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0xD0;
        cpu.clc();

        assert_eq!(cpu.step(&mut bus), Ok(ADC_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x60);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn adc_can_propagate_carry_to_next_byte() {
        let program = [
            // CLC
            OPCODE_CLC,
            // Low byte: $FF + $01
            OPCODE_LDA_IMMEDIATE,
            0xFF,
            OPCODE_ADC_IMMEDIATE,
            0x01,
            OPCODE_STA_ZERO_PAGE,
            0x10,
            // High byte: $00 + $00 + carry
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_ADC_IMMEDIATE,
            0x00,
            OPCODE_STA_ZERO_PAGE,
            0x11,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..7 {
            cpu.step(&mut bus)
                .expect("instruction should be successful");
        }

        assert_eq!(bus.read(0x0010), 0x00);

        assert_eq!(bus.read(0x0011), 0x01);

        assert_eq!(cpu.a(), 0x01);
        assert!(!cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn sbc_subtracts_without_borrow() {
        let program = [OPCODE_SBC_IMMEDIATE, 0x03];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x05;
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(SBC_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x02);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn sbc_propagates_borrow_to_next_byte() {
        let program = [
            // Start with carry set so that the first subtraction does not have a borrow input.
            OPCODE_SEC,
            // Low byte: $00 - $01
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_SBC_IMMEDIATE,
            0x01,
            OPCODE_STA_ZERO_PAGE,
            0x10,
            // High byte: $01 - $00 - borrow
            OPCODE_LDA_IMMEDIATE,
            0x01,
            OPCODE_SBC_IMMEDIATE,
            0x00,
            OPCODE_STA_ZERO_PAGE,
            0x11,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..7 {
            cpu.step(&mut bus)
                .expect("instruction should be successful");
        }

        assert_eq!(bus.read(0x0010), 0xFF);

        assert_eq!(bus.read(0x0011), 0x00);

        assert_eq!(cpu.a(), 0x00);

        // Dont have borrow output, so carry is set
        assert!(cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn sbc_uses_borrow_when_carry_is_clear() {
        let mut cpu = Cpu::new();

        cpu.a = 0x05;
        cpu.clc();
        cpu.sbc(0x03);

        // C = 0 means one borrow enters: 5 - 3 - 1 = 1.
        assert_eq!(cpu.a(), 0x01);
        assert!(cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn sbc_clears_carry_when_unsigned_borrow_occurs() {
        let mut cpu = Cpu::new();

        cpu.a = 0x03;
        // Set carry to 1 because 3 - 5 dont have borrow input
        // but remember 3 - 5 will be have borrow output, so carry will be cleared
        cpu.sec();
        cpu.sbc(0x05);

        assert_eq!(cpu.a(), 0xFE);
        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(!cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn sbc_sets_signed_overflow() {
        let mut cpu = Cpu::new();

        cpu.a = 0x80;
        cpu.sec();
        cpu.sbc(0x01);

        // -128 - 1 = -129, outside the signed 8-bit range.
        assert_eq!(cpu.a(), 0x7F);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cmp_immediate_sets_carry_and_zero_for_equal_values() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x42, OPCODE_CMP_IMMEDIATE, 0x42];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));
        assert_eq!(cpu.step(&mut bus), Ok(CMP_IMMEDIATE_CYCLES));

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cpx_only_changes_carry_zero_and_negative_flags() {
        let mut cpu = Cpu::new();

        cpu.status |= FLAG_DECIMAL | FLAG_OVERFLOW;

        let preserved_mask = !(FLAG_CARRY | FLAG_ZERO | FLAG_NEGATIVE);

        let status_before = cpu.status() & preserved_mask;

        cpu.ldx(0x03);
        cpu.cpx(0x05);

        let status_after = cpu.status() & preserved_mask;

        assert_eq!(status_after, status_before);

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cpx_immediate_clears_carry_and_sets_negative_when_x_is_less() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x10, OPCODE_CPX_IMMEDIATE, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));
        assert_eq!(cpu.step(&mut bus), Ok(CPX_IMMEDIATE_CYCLES));

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cpy_immediate_sets_carry_when_y_is_greater() {
        let program = [OPCODE_LDY_IMMEDIATE, 0x20, OPCODE_CPY_IMMEDIATE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDY_IMMEDIATE_CYCLES));
        assert_eq!(cpu.step(&mut bus), Ok(CPY_IMMEDIATE_CYCLES));

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn relative_offset_read_byte_as_i8() {
        let program = [0x7F, 0x80, 0xFB];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.relative_offset(&mut bus), 127);

        assert_eq!(cpu.relative_offset(&mut bus), -128);

        assert_eq!(cpu.relative_offset(&mut bus), -5);

        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn branch_not_taken_does_not_change_pc() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.pc = 0x8123;

        let cpu_cycles = cpu.branch_relative(&mut bus, false, -5);

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES);

        assert_eq!(cpu.pc(), 0x8123);
    }

    #[test]
    fn branch_taken_jumps_forward() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.pc = 0x8002;

        let cpu_cycles = cpu.branch_relative(&mut bus, true, 5);

        assert_eq!(cpu.pc(), 0x8007);

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES);
    }

    #[test]
    fn branch_taken_jumps_backward() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.pc = 0x8007;

        let cpu_cycles = cpu.branch_relative(&mut bus, true, -5);

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES);
    }

    #[test]
    fn branch_taken_jumps_forward_across_page_boundary() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.pc = 0x80FF;

        let cpu_cycles = cpu.branch_relative(&mut bus, true, 1);

        assert_eq!(cpu.pc(), 0x8100);

        assert_eq!(
            cpu_cycles,
            BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
    }

    #[test]
    fn taken_branch_performs_one_dummy_read() {
        let program = [OPCODE_BNE, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, false);
        bus.clear_access_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );

        assert_eq!(
            bus.access_log(),
            &[
                BusAccess::Read {
                    address: 0x8000,
                    value: OPCODE_BNE,
                },
                BusAccess::Read {
                    address: 0x8001,
                    value: 0x02,
                },
                // Taken branch dummy read from the sequential PC.
                BusAccess::Read {
                    address: 0x8002,
                    value: OPCODE_NOP,
                },
            ],
        );
    }

    #[test]
    fn page_crossing_branch_performs_two_dummy_reads() {
        let mut program = vec![OPCODE_NOP; 0x100];

        program[0xFE] = OPCODE_BNE;
        program[0xFF] = 0xFE;

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.pc = 0x80FE;
        cpu.set_flag(FLAG_ZERO, false);
        bus.clear_access_log();

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES + BRANCH_PAGE_CROSS_EXTRA_CYCLES,),
        );

        assert_eq!(
            bus.access_log(),
            &[
                BusAccess::Read {
                    address: 0x80FE,
                    value: OPCODE_BNE,
                },
                BusAccess::Read {
                    address: 0x80FF,
                    value: 0xFE,
                },
                // First dummy read: sequential PC after the operand.
                BusAccess::Read {
                    address: 0x8100,
                    value: 0x00,
                },
                // Second dummy read: provisional address with the old PCH.
                BusAccess::Read {
                    address: 0x81FE,
                    value: 0x00,
                },
            ],
        );
    }

    #[test]
    fn branch_not_taken_performs_one_irq_poll() {
        let program = [OPCODE_BNE, 0x02, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // BNE is not taken when Z = 1.
        cpu.set_flag(FLAG_ZERO, true);
        cpu.clear_irq_poll_count();

        let cpu_cycles = cpu.step(&mut bus).expect("BNE should succeed");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES);
        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.irq_poll_count(), 1);
    }

    #[test]
    fn bne_does_not_branch_when_zero_flag_is_set() {
        let program = [OPCODE_BNE, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, true);

        let status_before = cpu.status();

        let cpu_cycles = cpu.step(&mut bus).expect("BNE should be successful");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn bne_branch_forward_when_zero_flag_not_set() {
        let program = [OPCODE_BNE, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, false);

        let cpu_cycles = cpu.step(&mut bus).expect("BNE should be successful");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES);

        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bne_branch_backward_when_zero_flag_not_set() {
        let program = [
            OPCODE_NOP, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP, OPCODE_BNE, 0xFB,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.pc = 0x8005;
        cpu.set_flag(FLAG_ZERO, false);

        let cpu_cycles = cpu.step(&mut bus).expect("BNE should be successful");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);
        assert!(!cpu.get_flag(FLAG_ZERO));
    }

    #[test]
    fn bne_branch_uses_four_cycles_when_page_crossed() {
        let mut program = vec![OPCODE_NOP; 0x100];

        program[0xFE] = OPCODE_BNE;
        program[0xFF] = 0xFE;

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.pc = 0x80FE;
        cpu.set_flag(FLAG_ZERO, false);

        let cpu_cycles = cpu.step(&mut bus).expect("BNE should be successful");

        assert_eq!(cpu.pc(), 0x80FE);

        assert_eq!(
            cpu_cycles,
            BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
    }

    #[test]
    fn beq_branches_when_zero_flag_is_set() {
        let program = [OPCODE_BEQ, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, true);

        let cpu_cycles = cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES);

        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn beq_does_not_branch_when_zero_flag_is_clear() {
        let program = [OPCODE_BEQ, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, false);

        let status_before = cpu.status();

        let cpu_cycles = cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu_cycles, BRANCH_BASE_CYCLES);

        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn beq_branch_uses_four_cycles_when_page_crossed() {
        let mut program = vec![OPCODE_NOP; 0x100];

        program[0xFE] = OPCODE_BEQ;
        program[0xFF] = 0xFE;

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.pc = 0x80FE;
        cpu.set_flag(FLAG_ZERO, true);

        let cpu_cycles = cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x80FE);

        assert_eq!(
            cpu_cycles,
            BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
    }

    #[test]
    fn bcc_branches_when_carry_is_clear() {
        let program = [OPCODE_BCC, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_CARRY, false);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bcc_does_not_branch_when_carry_is_set() {
        let program = [OPCODE_BCC, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_CARRY, true);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn bcc_can_detect_borrow_after_sbc() {
        let program = [
            // $8000: SEC
            OPCODE_SEC,
            // $8001: LDA #$00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // $8003: SBC #$01
            OPCODE_SBC_IMMEDIATE,
            0x01,
            // $8005: BCC $800C
            OPCODE_BCC,
            0x05,
            // $8007: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8009: JMP $800E
            OPCODE_JMP_ABSOLUTE,
            0x0E,
            0x80,
            // $800C: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
            // $800E: NOP
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // SEC
        cpu.step(&mut bus).expect("SEC should be successful");

        // LDA #$00
        cpu.step(&mut bus).expect("LDA should be successful");

        // SBC #$01
        cpu.step(&mut bus).expect("SBC should be successful");

        assert_eq!(cpu.a(), 0xFF);
        assert!(!cpu.get_flag(FLAG_CARRY));

        // BCC taken
        cpu.step(&mut bus).expect("BCC should be successful");

        assert_eq!(cpu.pc(), 0x800C);

        // Borrow path
        cpu.step(&mut bus)
            .expect("LDA borrow path should be successful");

        assert_eq!(cpu.a(), 0x22);
        assert_eq!(cpu.pc(), 0x800E);
    }

    #[test]
    fn bcs_branches_when_carry_is_set() {
        let program = [OPCODE_BCS, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_CARRY, true);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bcs_does_not_branch_when_carry_is_clear() {
        let program = [OPCODE_BCS, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_CARRY, false);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn bcs_can_detect_no_borrow_after_sbc() {
        let program = [
            // $8000: SEC
            OPCODE_SEC,
            // $8001: LDA #$10
            OPCODE_LDA_IMMEDIATE,
            0x10,
            // $8003: SBC #$01
            OPCODE_SBC_IMMEDIATE,
            0x01,
            // $8005: BCS $8009
            OPCODE_BCS,
            0x02,
            // $8007: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8009: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus).expect("SEC should be successful");

        cpu.step(&mut bus).expect("LDA should be successful");

        cpu.step(&mut bus).expect("SBC should be successful");

        assert_eq!(cpu.a(), 0x0F);
        assert!(cpu.get_flag(FLAG_CARRY));

        cpu.step(&mut bus).expect("BCS should be successful");

        assert_eq!(cpu.pc(), 0x8009);

        cpu.step(&mut bus).expect("LDA target should be successful");

        assert_eq!(cpu.a(), 0x22);
    }

    #[test]
    fn bcs_can_detect_carry_after_adc() {
        let program = [
            OPCODE_CLC,
            OPCODE_LDA_IMMEDIATE,
            0xFF,
            OPCODE_ADC_IMMEDIATE,
            0x01,
            OPCODE_BCS,
            0x02,
            OPCODE_LDA_IMMEDIATE,
            0x11,
            OPCODE_LDA_IMMEDIATE,
            0x22,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus).expect("CLC should be successful");

        cpu.step(&mut bus).expect("LDA should be successful");

        cpu.step(&mut bus).expect("ADC should be successful");

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_CARRY));

        cpu.step(&mut bus).expect("BCS should be successful");

        assert_eq!(cpu.pc(), 0x8009);

        cpu.step(&mut bus).expect("LDA target should be successful");

        assert_eq!(cpu.a(), 0x22);
    }

    #[test]
    fn bpl_branches_when_negative_is_clear() {
        let program = [OPCODE_BPL, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_NEGATIVE, false);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bpl_does_not_branch_when_negative_is_set() {
        let program = [OPCODE_BPL, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_NEGATIVE, true);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn bmi_branches_when_negative_is_set() {
        let program = [OPCODE_BMI, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_NEGATIVE, true);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bmi_does_not_branch_when_negative_is_clear() {
        let program = [OPCODE_BMI, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_NEGATIVE, false);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn bvc_branches_when_overflow_is_clear() {
        let program = [OPCODE_BVC, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_OVERFLOW, false);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bvc_does_not_branch_when_overflow_is_set() {
        let program = [OPCODE_BVC, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn bvs_branches_when_overflow_is_set() {
        let program = [OPCODE_BVS, 0x02, OPCODE_NOP, OPCODE_NOP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(
            cpu.step(&mut bus),
            Ok(BRANCH_BASE_CYCLES + BRANCH_TAKEN_EXTRA_CYCLES)
        );
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bvs_does_not_branch_when_overflow_is_clear() {
        let program = [OPCODE_BVS, 0x7F, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.set_flag(FLAG_OVERFLOW, false);

        assert_eq!(cpu.step(&mut bus), Ok(BRANCH_BASE_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn loop_increments_x_until_five() {
        let program = [
            // $8000: LDX #$00
            OPCODE_LDX_IMMEDIATE,
            0x00,
            // $8002: INX
            OPCODE_INX,
            // $8003: CPX #$05
            OPCODE_CPX_IMMEDIATE,
            0x05,
            // $8005: BNE $8002
            OPCODE_BNE,
            0xFB,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // 1 LDX, then 5 × (INX, CPX, BNE).
        for _ in 0..16 {
            cpu.step(&mut bus)
                .expect("loop instruction should be successful");
        }

        assert_eq!(cpu.x(), 0x05);
        assert_eq!(cpu.pc(), 0x8007);

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn loop_until_five_uses_36_cycles() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x00,
            OPCODE_INX,
            OPCODE_CPX_IMMEDIATE,
            0x05,
            OPCODE_BNE,
            0xFB,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..16 {
            let cpu_cycles = cpu
                .step(&mut bus)
                .expect("loop instruction should be successful");

            total_cpu_cycles += u32::from(cpu_cycles);
        }

        assert_eq!(total_cpu_cycles, 36);
        assert_eq!(cpu.x(), 0x05);
        assert_eq!(cpu.pc(), 0x8007);
    }

    #[test]
    fn bne_does_not_change_cpx_result_flags() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x05,
            OPCODE_CPX_IMMEDIATE,
            0x05,
            OPCODE_BNE,
            0x7F,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus).expect("LDX should be successful");

        cpu.step(&mut bus).expect("CPX should be successful");

        let status_after_cpx = cpu.status();

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.step(&mut bus).expect("BNE should be successful");

        assert_eq!(cpu.status(), status_after_cpx);

        assert_eq!(cpu.pc(), 0x8006);
    }

    #[test]
    fn jmp_changes_program_counter() {
        let mut cpu = Cpu::new();

        cpu.pc = 0x8000;

        cpu.jmp(0xC123);

        assert_eq!(cpu.pc(), 0xC123);
    }

    #[test]
    fn jmp_indirect_reads_pointer_and_jumps_to_target() {
        let program = [OPCODE_JMP_INDIRECT, 0x00, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0200, 0x00);
        bus.write(0x0201, 0x81);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(JMP_INDIRECT_CYCLES));
        assert_eq!(cpu.pc(), 0x8100);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_JMP_INDIRECT),
                (0x8001, 0x00),
                (0x8002, 0x02),
                (0x0200, 0x00),
                (0x0201, 0x81),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn jmp_indirect_preserves_the_6502_page_wrap_bug() {
        let program = [OPCODE_JMP_INDIRECT, 0xFF, 0x02];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x02FF, 0x34);
        bus.write(0x0200, 0x12);
        bus.write(0x0300, 0x99);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(JMP_INDIRECT_CYCLES));

        // The high byte comes from $0200, not $0300.
        assert_eq!(cpu.pc(), 0x1234);
        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_JMP_INDIRECT),
                (0x8001, 0xFF),
                (0x8002, 0x02),
                (0x02FF, 0x34),
                (0x0200, 0x12),
            ]
        );
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn jmp_absolute_jumps_to_target_address() {
        let program = [
            OPCODE_JMP_ABSOLUTE,
            0x05,
            0x80,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("JMP absolute should be successful");

        assert_eq!(cpu_cycles, JMP_ABSOLUTE_CYCLES);

        assert_eq!(cpu.pc(), 0x8005);
    }

    #[test]
    fn jmp_absolute_should_not_have_page_crossing_penalty() {
        let program = [OPCODE_JMP_ABSOLUTE, 0x00, 0x81];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let cpu_cycles = cpu
            .step(&mut bus)
            .expect("JMP absolute should be successful");

        assert_eq!(cpu.pc(), 0x8100);

        assert_eq!(cpu_cycles, JMP_ABSOLUTE_CYCLES);
    }

    #[test]
    fn jmp_absolute_only_changes_program_counter() {
        let program = [OPCODE_JMP_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.lda(0x42);
        cpu.ldx(0x11);
        cpu.ldy(0x22);

        cpu.status |= FLAG_CARRY | FLAG_ZERO | FLAG_NEGATIVE | FLAG_OVERFLOW;

        let a_before = cpu.a();
        let x_before = cpu.x();
        let y_before = cpu.y();
        let sp_before = cpu.sp();
        let status_before = cpu.status();

        cpu.step(&mut bus)
            .expect("JMP absolute should be successful");

        assert_eq!(cpu.pc(), 0x1234);

        assert_eq!(cpu.a(), a_before);
        assert_eq!(cpu.x(), x_before);
        assert_eq!(cpu.y(), y_before);
        assert_eq!(cpu.sp(), sp_before);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn if_else_selects_equal_branch() {
        let program = [
            // $8000: LDX #$05
            OPCODE_LDX_IMMEDIATE,
            0x05,
            // $8002: CPX #$05
            OPCODE_CPX_IMMEDIATE,
            0x05,
            // $8004: BEQ $800B
            OPCODE_BEQ,
            0x05,
            // $8006: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8008: JMP $800D
            OPCODE_JMP_ABSOLUTE,
            0x0D,
            0x80,
            // $800B: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
            // $800D: NOP
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDX #$05
        cpu.step(&mut bus).expect("LDX should be successful");

        // CPX #$05
        cpu.step(&mut bus).expect("CPX should be successful");

        assert!(cpu.get_flag(FLAG_ZERO));

        // BEQ $800B
        cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x800B);

        // LDA #$22
        cpu.step(&mut bus)
            .expect("LDA in equal branch should be successful");

        assert_eq!(cpu.a(), 0x22);
        assert_eq!(cpu.pc(), 0x800D);
    }

    #[test]
    fn if_else_selects_not_equal_branch() {
        let program = [
            // $8000: LDX #$04
            OPCODE_LDX_IMMEDIATE,
            0x04,
            // $8002: CPX #$05
            OPCODE_CPX_IMMEDIATE,
            0x05,
            // $8004: BEQ $800B
            OPCODE_BEQ,
            0x05,
            // $8006: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8008: JMP $800D
            OPCODE_JMP_ABSOLUTE,
            0x0D,
            0x80,
            // $800B: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
            // $800D: NOP
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDX #$04
        cpu.step(&mut bus).expect("LDX should be successful");

        // CPX #$05
        cpu.step(&mut bus).expect("CPX should be successful");

        assert!(!cpu.get_flag(FLAG_ZERO));

        // BEQ tidak diambil.
        cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x8006);

        // LDA #$11
        cpu.step(&mut bus)
            .expect("LDA in not equal branch should be successful");

        assert_eq!(cpu.a(), 0x11);
        assert_eq!(cpu.pc(), 0x8008);

        // JMP end
        cpu.step(&mut bus).expect("JMP should be successful");

        assert_eq!(cpu.pc(), 0x800D);
        assert_eq!(cpu.a(), 0x11);
    }

    #[test]
    fn equal_branch_uses_nine_cycles() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x05,
            OPCODE_CPX_IMMEDIATE,
            0x05,
            OPCODE_BEQ,
            0x05,
            OPCODE_LDA_IMMEDIATE,
            0x11,
            OPCODE_JMP_ABSOLUTE,
            0x0D,
            0x80,
            OPCODE_LDA_IMMEDIATE,
            0x22,
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..4 {
            total_cpu_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cpu_cycles, 9);
        assert_eq!(cpu.a(), 0x22);
        assert_eq!(cpu.pc(), 0x800D);
    }

    #[test]
    fn not_equal_branch_uses_eleven_cycles() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x04,
            OPCODE_CPX_IMMEDIATE,
            0x05,
            OPCODE_BEQ,
            0x05,
            OPCODE_LDA_IMMEDIATE,
            0x11,
            OPCODE_JMP_ABSOLUTE,
            0x0D,
            0x80,
            OPCODE_LDA_IMMEDIATE,
            0x22,
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..5 {
            total_cpu_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cpu_cycles, 11);
        assert_eq!(cpu.a(), 0x11);
        assert_eq!(cpu.pc(), 0x800D);
    }

    #[test]
    fn stack_push_u16_stores_high_then_low() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        assert_eq!(cpu.sp(), 0xFD);

        cpu.stack_push_u16(&mut bus, 0x1234);

        assert_eq!(bus.read(0x01FD), 0x12);

        assert_eq!(bus.read(0x01FC), 0x34);

        assert_eq!(cpu.sp(), 0xFB);
    }

    #[test]
    fn stack_u16_can_be_pushed_and_popped_back() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.stack_push_u16(&mut bus, 0xC123);

        assert_eq!(cpu.sp(), 0xFB);

        let value = cpu.stack_pop_u16(&mut bus);

        assert_eq!(value, 0xC123);
        assert_eq!(cpu.sp(), RESET_STACK_POINTER);
    }

    #[test]
    fn jsr_stores_return_address_and_changes_pc() {
        let program = [OPCODE_JSR_ABSOLUTE, 0x00, 0xC0];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);
        bus.clear_access_log();

        let cpu_cycles = cpu.step(&mut bus).expect("JSR should be successful");

        assert_eq!(cpu_cycles, JSR_ABSOLUTE_CYCLES);
        assert_eq!(cpu.pc(), 0xC000);
        assert_eq!(cpu.sp(), 0xFB);

        assert_eq!(
            bus.access_log(),
            &[
                BusAccess::Read {
                    address: 0x8000,
                    value: OPCODE_JSR_ABSOLUTE,
                },
                BusAccess::Read {
                    address: 0x8001,
                    value: 0x00,
                },
                BusAccess::Read {
                    address: 0x8002,
                    value: 0xC0,
                },
                BusAccess::Write {
                    address: 0x01FD,
                    value: 0x80,
                },
                BusAccess::Write {
                    address: 0x01FC,
                    value: 0x02,
                },
            ]
        );
    }

    #[test]
    fn rts_pops_return_address_and_adds_one() {
        let program = [OPCODE_RTS];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.stack_push_u16(&mut bus, 0x8123);
        bus.clear_access_log();

        let cpu_cycles = cpu.step(&mut bus).expect("RTS should be successful");

        assert_eq!(cpu_cycles, RTS_CYCLES);
        assert_eq!(cpu.pc(), 0x8124);
        assert_eq!(cpu.sp(), RESET_STACK_POINTER);

        assert_eq!(
            bus.access_log(),
            &[
                BusAccess::Read {
                    address: 0x8000,
                    value: OPCODE_RTS,
                },
                BusAccess::Read {
                    address: 0x01FC,
                    value: 0x23,
                },
                BusAccess::Read {
                    address: 0x01FD,
                    value: 0x81,
                },
            ]
        );
    }

    #[test]
    fn jsr_then_rts_returns_to_instruction_after_jsr() {
        let program = [OPCODE_JSR_ABSOLUTE, 0x04, 0x80, OPCODE_NOP, OPCODE_RTS];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(JSR_ABSOLUTE_CYCLES));
        assert_eq!(cpu.pc(), 0x8004);
        assert_eq!(cpu.sp(), 0xFB);

        assert_eq!(cpu.step(&mut bus), Ok(RTS_CYCLES));
        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(cpu.sp(), RESET_STACK_POINTER);
    }

    #[test]
    fn subroutine_call_and_return_uses_expected_cycles() {
        let program = [
            // $8000: JSR $8006
            OPCODE_JSR_ABSOLUTE,
            0x06,
            0x80,
            // $8003-$8005
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            // $8006: LDA #$42
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // $8008: RTS
            OPCODE_RTS,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..3 {
            total_cpu_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cpu_cycles, 14);
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(cpu.sp(), 0xFD);
    }

    #[test]
    fn nested_subroutine_uses_stack_in_lifo_manner() {
        let program = [
            // $8000: JSR $8008
            OPCODE_JSR_ABSOLUTE,
            0x08,
            0x80,
            // $8003-$8007
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            // $8008: JSR $800D
            OPCODE_JSR_ABSOLUTE,
            0x0D,
            0x80,
            // $800B: RTS dari first
            OPCODE_RTS,
            // $800C: filler
            OPCODE_NOP,
            // $800D: LDA #$42
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // $800F: RTS dari second
            OPCODE_RTS,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // Main → first
        cpu.step(&mut bus).expect("First JSR should be successful");

        assert_eq!(cpu.pc(), 0x8008);
        assert_eq!(cpu.sp(), 0xFB);

        // First → second
        cpu.step(&mut bus).expect("Second JSR should be successful");

        assert_eq!(cpu.pc(), 0x800D);
        assert_eq!(cpu.sp(), 0xF9);

        assert_eq!(bus.read(0x01FD), 0x80);

        assert_eq!(bus.read(0x01FC), 0x02);

        assert_eq!(bus.read(0x01FB), 0x80);

        assert_eq!(bus.read(0x01FA), 0x0A);

        // LDA #$42
        cpu.step(&mut bus).expect("LDA should be successful");

        assert_eq!(cpu.a(), 0x42);

        // Second RTS -> back to first at $800B
        cpu.step(&mut bus).expect("Second RTS should be successful");

        assert_eq!(cpu.pc(), 0x800B);
        assert_eq!(cpu.sp(), 0xFB);

        // First RTS -> back to main at $8003
        cpu.step(&mut bus).expect("First RTS should be successful");

        assert_eq!(cpu.pc(), 0x8003);
        assert_eq!(cpu.sp(), 0xFD);
        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn status_for_php_forces_break_and_unused_flags_to_be_set() {
        let mut cpu = Cpu::new();

        cpu.status = FLAG_CARRY | FLAG_ZERO | FLAG_INTERRUPT_DISABLE;

        let value = cpu.status_for_stack(true);

        assert!(value & FLAG_CARRY != 0);
        assert!(value & FLAG_ZERO != 0);
        assert!(value & FLAG_INTERRUPT_DISABLE != 0);

        assert!(value & FLAG_BREAK != 0);
        assert!(value & FLAG_UNUSED != 0);
    }

    #[test]
    fn status_for_interrupt_clears_break_and_sets_unused() {
        let mut cpu = Cpu::new();

        cpu.status = FLAG_BREAK;

        let value = cpu.status_for_stack(false);

        assert_eq!(value & FLAG_BREAK, 0);
        assert!(value & FLAG_UNUSED != 0);
    }

    #[test]
    fn restore_status_ignores_break_and_unused_from_stack() {
        let mut cpu = Cpu::new();

        let pulled_value = FLAG_NEGATIVE | FLAG_OVERFLOW | FLAG_BREAK | FLAG_CARRY;

        cpu.restore_status_from_stack(pulled_value);

        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_CARRY));

        assert!(!cpu.get_flag(FLAG_BREAK));
        assert!(cpu.get_flag(FLAG_UNUSED));

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_DECIMAL));
    }

    #[test]
    fn pha_pushes_accumulator_to_stack() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.lda(0x42);

        let status_before = cpu.status();

        assert_eq!(cpu.sp(), 0xFD);

        cpu.pha(&mut bus);

        assert_eq!(bus.read(0x01FD), 0x42);

        assert_eq!(cpu.sp(), 0xFC);
        assert_eq!(cpu.a(), 0x42);

        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn pla_pulls_value_from_stack_into_accumulator() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.stack_push(&mut bus, 0x42);

        assert_eq!(cpu.sp(), 0xFC);

        cpu.pla(&mut bus);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.sp(), 0xFD);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.stack_push(&mut bus, 0x00);

        assert_eq!(cpu.sp(), 0xFC);

        cpu.pla(&mut bus);

        assert_eq!(cpu.a(), 0x00);
        assert_eq!(cpu.sp(), 0xFD);

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.stack_push(&mut bus, 0xFF);

        assert_eq!(cpu.sp(), 0xFC);

        cpu.pla(&mut bus);

        assert_eq!(cpu.a(), 0xFF);
        assert_eq!(cpu.sp(), 0xFD);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn php_pushes_status_with_break_and_unused_set() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.status = FLAG_CARRY | FLAG_ZERO | FLAG_INTERRUPT_DISABLE | FLAG_NEGATIVE | FLAG_UNUSED;

        let internal_before = cpu.status();

        cpu.php(&mut bus);

        let pushed = bus.read(0x01FD);

        let expected = internal_before | FLAG_BREAK | FLAG_UNUSED;

        assert_eq!(pushed, expected);

        assert!(pushed & FLAG_BREAK != 0);
        assert!(pushed & FLAG_UNUSED != 0);

        assert_eq!(cpu.status(), internal_before);

        assert_eq!(cpu.sp(), 0xFC);
    }

    #[test]
    fn plp_restores_flags_from_stack() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        let stacked_status =
            FLAG_CARRY | FLAG_ZERO | FLAG_DECIMAL | FLAG_OVERFLOW | FLAG_NEGATIVE | FLAG_BREAK;

        cpu.stack_push(&mut bus, stacked_status);

        cpu.plp(&mut bus);

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        assert!(!cpu.get_flag(FLAG_BREAK));
        assert!(cpu.get_flag(FLAG_UNUSED));

        assert_eq!(cpu.sp(), 0xFD);
    }

    #[test]
    fn brk_fetches_signature_pushes_state_and_reads_vector() {
        let program = [
            // $8000: BRK
            OPCODE_BRK, // $8001: BRK signature byte.
            0xAB,       // $8002: instruction after BRK.
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x9000);

        // Clear I so the pushed status shows the status before BRK.
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);

        cpu.set_flag(FLAG_CARRY, true);

        let status_before = cpu.status();
        let expected_stacked_status = status_before | FLAG_BREAK | FLAG_UNUSED;

        bus.clear_read_log();
        bus.clear_write_log();
        bus.clear_access_log();

        let cpu_cycles = cpu.step(&mut bus).expect("BRK should execute successfully");

        assert_eq!(cpu_cycles, BRK_CYCLES);
        assert_eq!(cpu_cycles, 7);

        assert_eq!(cpu.pc(), 0x9000);

        // Three bytes are pushed: PC high, PC low, and status.
        assert_eq!(cpu.sp(), 0xFA);

        // The CPU sets I after pushing the status byte.
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        assert_eq!(
            bus.access_log(),
            &[
                // Cycle 1: fetch BRK opcode.
                BusAccess::Read {
                    address: 0x8000,
                    value: OPCODE_BRK,
                },
                // Cycle 2: fetch and discard the signature byte.
                BusAccess::Read {
                    address: 0x8001,
                    value: 0xAB,
                },
                // Return address is $8002.
                // Cycle 3: push PC high.
                BusAccess::Write {
                    address: 0x01FD,
                    value: 0x80,
                },
                // Cycle 4: push PC low.
                BusAccess::Write {
                    address: 0x01FC,
                    value: 0x02,
                },
                // Cycle 5: push status with B = 1.
                BusAccess::Write {
                    address: 0x01FB,
                    value: expected_stacked_status,
                },
                // Cycle 6: fetch vector low from $FFFE and set I.
                BusAccess::Read {
                    address: 0xFFFE,
                    value: 0x00,
                },
                // Cycle 7: fetch vector high from $FFFF.
                BusAccess::Read {
                    address: 0xFFFF,
                    value: 0x90,
                },
            ]
        );
    }

    #[test]
    fn rti_restores_status_and_program_counter() {
        let program = [
            // $8000: RTI
            OPCODE_RTI, // $8001: dummy-read byte.
            0xAA,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let stacked_status = FLAG_CARRY | FLAG_DECIMAL | FLAG_OVERFLOW | FLAG_BREAK | FLAG_UNUSED;

        // Arrange the stack as it would be after BRK:
        // push PC high, push PC low, then push status.
        cpu.stack_push_u16(&mut bus, 0x3456);

        cpu.stack_push(&mut bus, stacked_status);

        assert_eq!(cpu.sp(), 0xFA);

        bus.clear_read_log();
        bus.clear_write_log();
        bus.clear_access_log();

        let cpu_cycles = cpu.step(&mut bus).expect("RTI should execute successfully");

        assert_eq!(cpu_cycles, RTI_CYCLES);
        assert_eq!(cpu_cycles, 6);

        assert_eq!(cpu.pc(), 0x3456);
        assert_eq!(cpu.sp(), 0xFD);

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        // B is not restored as a physical internal flag.
        assert!(!cpu.get_flag(FLAG_BREAK));

        // U is always represented as 1 internally.
        assert!(cpu.get_flag(FLAG_UNUSED));

        assert_eq!(
            bus.access_log(),
            &[
                // Cycle 1: fetch RTI opcode.
                BusAccess::Read {
                    address: 0x8000,
                    value: OPCODE_RTI,
                },
                // Cycle 2: dummy-read the next byte.
                BusAccess::Read {
                    address: 0x8001,
                    value: 0xAA,
                },
                // SP is $FA after the three pushes.
                // Cycle 3: dummy stack read.
                BusAccess::Read {
                    address: 0x01FA,
                    value: 0x00,
                },
                // Cycle 4: pull processor status.
                BusAccess::Read {
                    address: 0x01FB,
                    value: stacked_status,
                },
                // Cycle 5: pull PC low.
                BusAccess::Read {
                    address: 0x01FC,
                    value: 0x56,
                },
                // Cycle 6: pull PC high.
                BusAccess::Read {
                    address: 0x01FD,
                    value: 0x34,
                },
            ]
        );
    }

    #[test]
    fn brk_and_rti_enter_handler_then_return() {
        let mut program = vec![OPCODE_NOP; 0x13];

        // $8000: BRK
        program[0x00] = OPCODE_BRK;

        // $8001: BRK signature byte.
        program[0x01] = 0xAB;

        // $8002: LDA #$42
        program[0x02] = OPCODE_LDA_IMMEDIATE;
        program[0x03] = 0x42;

        // $8010: LDA #$99
        program[0x10] = OPCODE_LDA_IMMEDIATE;
        program[0x11] = 0x99;

        // $8012: RTI
        program[0x12] = OPCODE_RTI;

        let (mut cpu, mut bus) = build_cpu_with_program_and_irq_vector(&program, 0x8010);

        cpu.set_flag(FLAG_CARRY, true);
        cpu.set_flag(FLAG_INTERRUPT_DISABLE, false);

        let original_status = cpu.status();

        // BRK -> interrupt handler.
        let brk_cycles = cpu.step(&mut bus).expect("BRK should execute successfully");

        assert_eq!(brk_cycles, BRK_CYCLES);
        assert_eq!(cpu.pc(), 0x8010);
        assert_eq!(cpu.sp(), 0xFA);
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        // Handler: LDA #$99.
        cpu.step(&mut bus)
            .expect("Handler LDA should execute successfully");

        assert_eq!(cpu.a(), 0x99);
        assert_eq!(cpu.pc(), 0x8012);

        // RTI -> return to $8002.
        let rti_cycles = cpu.step(&mut bus).expect("RTI should execute successfully");

        assert_eq!(rti_cycles, RTI_CYCLES);
        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.sp(), 0xFD);

        // Restore the status from before BRK.
        assert_eq!(cpu.status(), (original_status & !FLAG_BREAK) | FLAG_UNUSED,);

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        // Caller instruction after the BRK signature byte.
        cpu.step(&mut bus)
            .expect("Caller LDA should execute successfully");

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn pha_performs_dummy_read_before_stack_write() {
        let program = [OPCODE_PHA, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x42;
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(PHA_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[(0x8000, OPCODE_PHA), (0x8001, OPCODE_NOP),]
        );
        assert_eq!(bus.write_log(), &[(0x01FD, 0x42)]);
    }

    #[test]
    fn php_performs_dummy_read_before_stack_write() {
        let program = [OPCODE_PHP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.status = FLAG_CARRY;
        let expected_status = cpu.status_for_stack(true);

        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(PHP_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[(0x8000, OPCODE_PHP), (0x8001, OPCODE_NOP),]
        );
        assert_eq!(bus.write_log(), &[(0x01FD, expected_status)]);
    }

    #[test]
    fn pla_performs_dummy_read_before_stack_read() {
        let program = [OPCODE_PLA, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.sp = 0xFC;
        bus.write(0x01FD, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(PLA_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[(0x8000, OPCODE_PLA), (0x01FC, 0x00), (0x01FD, 0x80),]
        );
        assert!(bus.write_log().is_empty());
        assert_eq!(cpu.a(), 0x80);
        assert_eq!(cpu.sp(), 0xFD);
    }

    #[test]
    fn plp_performs_dummy_read_before_stack_read() {
        let program = [OPCODE_PLP, OPCODE_NOP];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let stacked_status = FLAG_CARRY | FLAG_ZERO | FLAG_BREAK | FLAG_UNUSED;

        cpu.sp = 0xFC;
        bus.write(0x01FD, stacked_status);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(PLP_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_PLP),
                (0x01FC, 0x00),
                (0x01FD, stacked_status),
            ]
        );
        assert!(bus.write_log().is_empty());
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_BREAK));
        assert!(cpu.get_flag(FLAG_UNUSED));
        assert_eq!(cpu.sp(), 0xFD);
    }

    #[test]
    fn pha_and_pla_pushes_and_pulls_accumulator() {
        let program = [
            // $8000: LDA #$42
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // $8002: PHA
            OPCODE_PHA,
            // $8003: LDA #$00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // $8005: PLA
            OPCODE_PLA,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$42
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        // PHA
        assert_eq!(cpu.step(&mut bus), Ok(PHA_CYCLES));

        assert_eq!(cpu.sp(), 0xFC);
        assert_eq!(bus.read(0x01FD), 0x42);
        assert_eq!(cpu.pc(), 0x8003);

        // LDA #$00
        assert_eq!(cpu.step(&mut bus), Ok(LDA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert_eq!(cpu.pc(), 0x8005);

        // PLA
        assert_eq!(cpu.step(&mut bus), Ok(PLA_CYCLES));

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.sp(), 0xFD);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        assert_eq!(cpu.pc(), 0x8006);
    }

    #[test]
    fn pha_pla_program_uses_11_cycles() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x42,
            OPCODE_PHA,
            OPCODE_LDA_IMMEDIATE,
            0x00,
            OPCODE_PLA,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..4 {
            total_cpu_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("Instructions should be successful"),
            );
        }

        assert_eq!(total_cpu_cycles, 11);
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8006);
        assert_eq!(cpu.sp(), 0xFD);
    }

    #[test]
    fn php_and_plp_pushes_and_pulls_status() {
        let program = [
            // $8000: LDA #$00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // $8002: PHP
            OPCODE_PHP,
            // $8003: LDA #$80
            OPCODE_LDA_IMMEDIATE,
            0x80,
            // $8005: PLP
            OPCODE_PLP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$00
        cpu.step(&mut bus).expect("First LDA should be successful");

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        // PHP
        assert_eq!(cpu.step(&mut bus), Ok(PHP_CYCLES));

        let stacked_status = bus.read(0x01FD);

        assert!(stacked_status & FLAG_ZERO != 0);
        assert!(stacked_status & FLAG_BREAK != 0);
        assert!(stacked_status & FLAG_UNUSED != 0);

        assert_eq!(cpu.sp(), 0xFC);

        // LDA #$80
        cpu.step(&mut bus).expect("Second LDA should be successful");

        assert_eq!(cpu.a(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        // PLP
        assert_eq!(cpu.step(&mut bus), Ok(PLP_CYCLES));

        assert_eq!(cpu.a(), 0x80);

        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        assert!(!cpu.get_flag(FLAG_BREAK));
        assert!(cpu.get_flag(FLAG_UNUSED));

        assert_eq!(cpu.sp(), 0xFD);
        assert_eq!(cpu.pc(), 0x8006);
    }

    #[test]
    fn subroutine_can_preserve_accumulator_with_pha_pla() {
        let program = [
            // $8000: LDA #$42
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // $8002: JSR $8008
            OPCODE_JSR_ABSOLUTE,
            0x08,
            0x80,
            // $8005-$8007
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            // $8008: PHA
            OPCODE_PHA,
            // $8009: LDA #$00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // $800B: PLA
            OPCODE_PLA,
            // $800C: RTS
            OPCODE_RTS,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$42
        cpu.step(&mut bus).expect("LDA should be successful");

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.sp(), 0xFD);

        // JSR
        cpu.step(&mut bus).expect("JSR should be successful");

        assert_eq!(cpu.pc(), 0x8008);
        assert_eq!(cpu.sp(), 0xFB);

        // PHA
        cpu.step(&mut bus).expect("PHA should be successful");

        assert_eq!(cpu.sp(), 0xFA);

        // LDA #$00
        cpu.step(&mut bus)
            .expect("LDA in subroutine should be successful");

        assert_eq!(cpu.a(), 0x00);

        // PLA
        cpu.step(&mut bus).expect("PLA should be successful");

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.sp(), 0xFB);

        // RTS
        cpu.step(&mut bus).expect("RTS should be successful");

        assert_eq!(cpu.pc(), 0x8005);
        assert_eq!(cpu.sp(), 0xFD);
        assert_eq!(cpu.a(), 0x42);
    }

    #[test]
    fn tsx_copies_stack_pointer_to_x() {
        let mut cpu = Cpu::new();

        assert_eq!(cpu.sp(), RESET_STACK_POINTER);

        cpu.tsx();

        assert_eq!(cpu.x(), RESET_STACK_POINTER);
    }

    #[test]
    fn tsx_updates_zero_flag_when_stack_pointer_is_zero() {
        let mut cpu = Cpu::new();

        cpu.sp = 0x00;
        cpu.tsx();

        assert_eq!(cpu.x(), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tsx_updates_negative_flag_when_stack_pointer_has_bit_seven_set() {
        let mut cpu = Cpu::new();

        cpu.sp = 0x80;
        cpu.tsx();

        assert_eq!(cpu.x(), 0x80);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn tsx_does_not_change_the_stack_pointer() {
        let mut cpu = Cpu::new();

        cpu.sp = 0x42;
        cpu.tsx();

        assert_eq!(cpu.x(), 0x42);
        assert_eq!(cpu.sp(), 0x42);
    }

    #[test]
    fn tsx_opcode_transfers_stack_pointer_to_x() {
        let program = [OPCODE_TSX];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.sp = 0x80;

        assert_eq!(cpu.step(&mut bus), Ok(TSX_CYCLES));
        assert_eq!(cpu.x(), 0x80);
        assert_eq!(cpu.pc(), 0x8001);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn txs_opcode_transfers_x_to_stack_pointer_without_changing_flags() {
        let program = [OPCODE_LDX_IMMEDIATE, 0x00, OPCODE_TXS];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));
        assert!(cpu.get_flag(FLAG_ZERO));

        assert_eq!(cpu.step(&mut bus), Ok(TXS_CYCLES));
        assert_eq!(cpu.sp(), 0x00);
        assert_eq!(cpu.pc(), 0x8003);
        assert!(cpu.get_flag(FLAG_ZERO));
    }

    #[test]
    fn txs_does_not_change_status_flags() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x00);

        assert!(cpu.get_flag(FLAG_ZERO));

        cpu.status |= FLAG_CARRY | FLAG_OVERFLOW;

        let status_before = cpu.status();

        cpu.txs();

        assert_eq!(cpu.sp(), 0x00);

        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn stack_pointer_can_be_moved_through_x() {
        let mut cpu = Cpu::new();

        cpu.ldx(0x80);
        cpu.txs();

        assert_eq!(cpu.sp(), 0x80);

        cpu.ldx(0x00);

        assert_eq!(cpu.x(), 0x00);
        assert_eq!(cpu.sp(), 0x80);

        cpu.tsx();

        assert_eq!(cpu.x(), 0x80);
        assert_eq!(cpu.sp(), 0x80);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn txs_changes_the_stack_pointer_position() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.ldx(0x80);
        cpu.txs();

        cpu.lda(0x42);
        cpu.pha(&mut bus);

        assert_eq!(bus.read(0x0180), 0x42);

        assert_eq!(cpu.sp(), 0x7F);
    }

    #[test]
    fn stack_keeps_pullable_after_txs() {
        let (mut cpu, mut bus) = build_cpu_with_program(&[]);

        cpu.ldx(0x80);
        cpu.txs();

        cpu.lda(0x55);
        cpu.pha(&mut bus);

        assert_eq!(cpu.sp(), 0x7F);

        cpu.lda(0x00);
        cpu.pla(&mut bus);

        assert_eq!(cpu.a(), 0x55);
        assert_eq!(cpu.sp(), 0x80);
    }

    #[test]
    fn txs_and_tsx_can_be_run_through_step() {
        let program = [
            // $8000: LDX #$80
            OPCODE_LDX_IMMEDIATE,
            0x80,
            // $8002: TXS
            OPCODE_TXS,
            // $8003: LDX #$00
            OPCODE_LDX_IMMEDIATE,
            0x00,
            // $8005: TSX
            OPCODE_TSX,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDX #$80
        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));

        assert_eq!(cpu.x(), 0x80);
        assert_eq!(cpu.pc(), 0x8002);

        // TXS
        assert_eq!(cpu.step(&mut bus), Ok(TXS_CYCLES));

        assert_eq!(cpu.sp(), 0x80);
        assert_eq!(cpu.pc(), 0x8003);

        // LDX #$00
        cpu.step(&mut bus).expect("Second LDX should be successful");

        assert_eq!(cpu.x(), 0x00);
        assert_eq!(cpu.sp(), 0x80);
        assert_eq!(cpu.pc(), 0x8005);

        // TSX
        assert_eq!(cpu.step(&mut bus), Ok(TSX_CYCLES));

        assert_eq!(cpu.x(), 0x80);
        assert_eq!(cpu.sp(), 0x80);
        assert_eq!(cpu.pc(), 0x8006);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn clc_and_sec_opcodes_update_only_the_carry_flag() {
        let program = [OPCODE_CLC, OPCODE_SEC];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.status |=
            FLAG_ZERO | FLAG_INTERRUPT_DISABLE | FLAG_DECIMAL | FLAG_OVERFLOW | FLAG_NEGATIVE;

        assert_eq!(cpu.step(&mut bus), Ok(CLC_CYCLES));
        assert_eq!(cpu.pc(), 0x8001);
        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        assert_eq!(cpu.step(&mut bus), Ok(SEC_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cli_and_sei_opcodes_update_only_interrupt_disable() {
        let program = [OPCODE_CLI, OPCODE_SEI];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.status |= FLAG_CARRY | FLAG_ZERO | FLAG_DECIMAL | FLAG_OVERFLOW | FLAG_NEGATIVE;

        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));

        assert_eq!(cpu.step(&mut bus), Ok(CLI_CYCLES));
        assert_eq!(cpu.pc(), 0x8001);
        assert!(!cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));

        assert_eq!(cpu.step(&mut bus), Ok(SEI_CYCLES));
        assert_eq!(cpu.pc(), 0x8002);
        assert!(cpu.get_flag(FLAG_INTERRUPT_DISABLE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_DECIMAL));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn iny_dex_and_dey_opcodes_run_through_step() {
        let program = [OPCODE_INY, OPCODE_DEX, OPCODE_DEY];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 0x02;

        assert_eq!(cpu.step(&mut bus), Ok(INY_CYCLES));
        assert_eq!(cpu.y(), 0x01);
        assert_eq!(cpu.pc(), 0x8001);

        assert_eq!(cpu.step(&mut bus), Ok(DEX_CYCLES));
        assert_eq!(cpu.x(), 0x01);
        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(cpu.step(&mut bus), Ok(DEY_CYCLES));
        assert_eq!(cpu.y(), 0x00);
        assert_eq!(cpu.pc(), 0x8003);
        assert!(cpu.get_flag(FLAG_ZERO));
    }

    #[test]
    fn transfer_stack_pointer_uses_eight_cycles() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x80,
            OPCODE_TXS,
            OPCODE_LDX_IMMEDIATE,
            0x00,
            OPCODE_TSX,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut total_cpu_cycles = 0u32;

        for _ in 0..4 {
            total_cpu_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cpu_cycles, 8);
        assert_eq!(cpu.pc(), 0x8006);
        assert_eq!(cpu.sp(), 0x80);
        assert_eq!(cpu.x(), 0x80);
    }

    #[test]
    fn and_accumulator_do_bitwise_and_logic() {
        let mut cpu = Cpu::new();

        cpu.lda(0b1100_1010);

        cpu.and_accumulator(0b1010_1111);

        assert_eq!(cpu.a(), 0b1000_1010);

        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn and_immediate_opcode_updates_accumulator_and_flags() {
        let program = [OPCODE_AND_IMMEDIATE, 0b0000_0000];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b1111_0000;

        assert_eq!(cpu.step(&mut bus), Ok(AND_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn ora_immediate_opcode_updates_accumulator_and_flags() {
        let program = [OPCODE_ORA_IMMEDIATE, 0b0000_0011];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b1000_0000;

        assert_eq!(cpu.step(&mut bus), Ok(ORA_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0b1000_0011);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn eor_immediate_opcode_updates_accumulator_and_flags() {
        let program = [OPCODE_EOR_IMMEDIATE, 0b1111_1111];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b1111_1111;

        assert_eq!(cpu.step(&mut bus), Ok(EOR_IMMEDIATE_CYCLES));

        assert_eq!(cpu.a(), 0);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn eor_with_ff_flips_all_accumulator_bits() {
        let mut cpu = Cpu::new();

        cpu.lda(0b0011_1100);
        cpu.eor(0b1111_1111);

        assert_eq!(cpu.a(), 0b1100_0011);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn bit_zero_page_reads_flags_from_memory_without_changing_accumulator() {
        let program = [OPCODE_BIT_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0x20;
        bus.write(0x0010, 0b1100_0000);

        assert_eq!(cpu.step(&mut bus), Ok(BIT_ZERO_PAGE_CYCLES));

        // A & memory is zero, but N and V come directly from memory.
        assert_eq!(cpu.a(), 0x20);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8002);
    }

    #[test]
    fn rol_accumulator_opcode_rotates_left_through_carry() {
        let program = [OPCODE_ROL_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b1001_0110;
        cpu.clc();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b0010_1100);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn rol_accumulator_uses_carry_as_input_bit() {
        let program = [OPCODE_ROL_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b0001_0010;
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b0010_0101);
        assert!(!cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn ror_accumulator_opcode_rotates_right_through_carry() {
        let program = [OPCODE_ROR_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b0110_1001;
        cpu.clc();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b0011_0100);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn ror_accumulator_uses_carry_as_input_bit() {
        let program = [OPCODE_ROR_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b0000_0010;
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b1000_0001);
        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn rol_and_ror_can_restore_accumulator_and_carry() {
        let mut cpu = Cpu::new();

        cpu.lda(0x95);
        cpu.sec();

        let original_a = cpu.a();
        let original_carry = cpu.get_flag(FLAG_CARRY);

        cpu.rol_accumulator();

        assert_eq!(cpu.a(), 0x2B);
        assert!(cpu.get_flag(FLAG_CARRY));

        cpu.ror_accumulator();

        assert_eq!(cpu.a(), original_a);

        assert_eq!(cpu.get_flag(FLAG_CARRY), original_carry);
    }

    #[test]
    fn asl_accumulator_opcode_shifts_left_and_sets_carry() {
        let program = [OPCODE_ASL_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b1000_0001;

        assert_eq!(cpu.step(&mut bus), Ok(ASL_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b0000_0010);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn lsr_accumulator_opcode_shifts_right_and_sets_carry() {
        let program = [OPCODE_LSR_ACCUMULATOR];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0b0000_0011;

        assert_eq!(cpu.step(&mut bus), Ok(LSR_ACCUMULATOR_CYCLES));

        assert_eq!(cpu.a(), 0b0000_0001);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8001);
    }

    #[test]
    fn asl_zero_page_performs_read_modify_write() {
        let program = [OPCODE_ASL_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0b1000_0001);
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ASL_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0b0000_0010);
        assert_eq!(
            bus.write_log(),
            &[(0x0010, 0b1000_0001), (0x0010, 0b0000_0010),]
        );
        assert!(cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn lsr_zero_page_performs_read_modify_write() {
        let program = [OPCODE_LSR_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0b0000_0011);
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LSR_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0b0000_0001);
        assert_eq!(
            bus.write_log(),
            &[(0x0010, 0b0000_0011), (0x0010, 0b0000_0001),]
        );
        assert!(cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn rol_zero_page_performs_read_modify_write() {
        let program = [OPCODE_ROL_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0b1000_0000);
        bus.clear_write_log();
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0b0000_0001);
        assert_eq!(
            bus.write_log(),
            &[(0x0010, 0b1000_0000), (0x0010, 0b0000_0001),]
        );
        assert!(cpu.get_flag(FLAG_CARRY));
    }

    #[test]
    fn ror_zero_page_performs_read_modify_write() {
        let program = [OPCODE_ROR_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0b0000_0001);
        bus.clear_write_log();
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0b1000_0000);
        assert_eq!(
            bus.write_log(),
            &[(0x0010, 0b0000_0001), (0x0010, 0b1000_0000),]
        );
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn asl_absolute_shifts_memory_left() {
        let program = [OPCODE_ASL_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0x81);
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ASL_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0x02);
        assert_eq!(bus.write_log(), &[(0x1234, 0x81), (0x1234, 0x02),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn lsr_absolute_shifts_memory_right() {
        let program = [OPCODE_LSR_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0x01);
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LSR_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0x00);
        assert_eq!(bus.write_log(), &[(0x1234, 0x01), (0x1234, 0x00),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn rol_absolute_rotates_memory_left_through_carry() {
        let program = [OPCODE_ROL_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0x80);
        bus.clear_write_log();
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0x01);
        assert_eq!(bus.write_log(), &[(0x1234, 0x80), (0x1234, 0x01),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn ror_absolute_rotates_memory_right_through_carry() {
        let program = [OPCODE_ROR_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0x01);
        bus.clear_write_log();
        cpu.sec();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0x80);
        assert_eq!(bus.write_log(), &[(0x1234, 0x01), (0x1234, 0x80),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn asl_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_ASL_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0x81);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ASL_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ASL_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0x81),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x81), (0x1300, 0x02),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(bus.read(0x1300), 0x02);
    }

    #[test]
    fn lsr_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_LSR_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0x03);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(LSR_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_LSR_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0x03),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x03), (0x1300, 0x01),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(bus.read(0x1300), 0x01);
    }

    #[test]
    fn rol_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_ROL_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0x80);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ROL_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ROL_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0x80),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x80), (0x1300, 0x01),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(bus.read(0x1300), 0x01);
    }

    #[test]
    fn ror_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_ROR_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0x01);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(ROR_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_ROR_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0x01),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x01), (0x1300, 0x80),]);
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(bus.read(0x1300), 0x80);
    }

    #[test]
    fn inc_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_INC_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0xFF);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(INC_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_INC_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0xFF),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0xFF), (0x1300, 0x00),]);
        assert_eq!(bus.read(0x1300), 0x00);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn dec_absolute_x_performs_seven_cycle_read_modify_write() {
        let program = [OPCODE_DEC_ABSOLUTE_X, 0xFF, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.x = 1;
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);
        bus.write(0x1200, 0xAA);
        bus.write(0x1300, 0x00);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(cpu.step(&mut bus), Ok(DEC_ABSOLUTE_X_CYCLES));

        assert_eq!(
            bus.read_log(),
            &[
                (0x8000, OPCODE_DEC_ABSOLUTE_X),
                (0x8001, 0xFF),
                (0x8002, 0x12),
                (0x1200, 0xAA),
                (0x1300, 0x00),
            ]
        );
        assert_eq!(bus.write_log(), &[(0x1300, 0x00), (0x1300, 0xFF),]);
        assert_eq!(bus.read(0x1300), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn inc_absolute_updates_memory_and_wraps_without_changing_carry_or_overflow() {
        let program = [OPCODE_INC_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0xFF);
        bus.clear_write_log();
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(cpu.step(&mut bus), Ok(INC_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0x00);
        assert_eq!(bus.write_log(), &[(0x1234, 0xFF), (0x1234, 0x00),]);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn dec_absolute_updates_memory_and_wraps_without_changing_carry_or_overflow() {
        let program = [OPCODE_DEC_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x1234, 0x00);
        bus.clear_write_log();
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(cpu.step(&mut bus), Ok(DEC_ABSOLUTE_CYCLES));

        assert_eq!(bus.read(0x1234), 0xFF);
        assert_eq!(bus.write_log(), &[(0x1234, 0x00), (0x1234, 0xFF),]);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn inc_zero_page_updates_memory_and_wraps_without_changing_carry_or_overflow() {
        let program = [OPCODE_INC_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0xFF);
        bus.clear_write_log();
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(cpu.step(&mut bus), Ok(INC_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0x00);
        assert_eq!(bus.write_log(), &[(0x0010, 0xFF), (0x0010, 0x00),]);
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn dec_zero_page_updates_memory_and_wraps_without_changing_carry_or_overflow() {
        let program = [OPCODE_DEC_ZERO_PAGE, 0x10];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        bus.write(0x0010, 0x00);
        bus.clear_write_log();
        cpu.sec();
        cpu.set_flag(FLAG_OVERFLOW, true);

        assert_eq!(cpu.step(&mut bus), Ok(DEC_ZERO_PAGE_CYCLES));

        assert_eq!(bus.read(0x0010), 0xFF);
        assert_eq!(bus.write_log(), &[(0x0010, 0x00), (0x0010, 0xFF),]);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
    }

    #[test]
    fn shift_and_rotate_zero_page_can_be_run_in_sequence() {
        let program = [
            // $8000: LDA #$81
            OPCODE_LDA_IMMEDIATE,
            0x81,
            // $8002: STA $10
            OPCODE_STA_ZERO_PAGE,
            0x10,
            // $8004: ASL $10
            OPCODE_ASL_ZERO_PAGE,
            0x10,
            // $8006: ROL $10
            OPCODE_ROL_ZERO_PAGE,
            0x10,
            // $8008: LSR $10
            OPCODE_LSR_ZERO_PAGE,
            0x10,
            // $800A: ROR $10
            OPCODE_ROR_ZERO_PAGE,
            0x10,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // LDA #$81
        cpu.step(&mut bus).expect("LDA should be successful");

        // STA $10
        cpu.step(&mut bus).expect("STA should be successful");

        assert_eq!(bus.read(0x0010), 0x81);

        bus.clear_write_log();

        // ASL $10
        cpu.step(&mut bus).expect("ASL should be successful");

        assert_eq!(bus.read(0x0010), 0x02);
        assert!(cpu.get_flag(FLAG_CARRY));

        // ROL $10
        cpu.step(&mut bus).expect("ROL should be successful");

        assert_eq!(bus.read(0x0010), 0x05);
        assert!(!cpu.get_flag(FLAG_CARRY));

        // LSR $10
        cpu.step(&mut bus).expect("LSR should be successful");

        assert_eq!(bus.read(0x0010), 0x02);
        assert!(cpu.get_flag(FLAG_CARRY));

        // ROR $10
        cpu.step(&mut bus).expect("ROR should be successful");

        assert_eq!(bus.read(0x0010), 0x81);
        assert!(!cpu.get_flag(FLAG_CARRY));

        // Memory version does not change A.
        assert_eq!(cpu.a(), 0x81);

        assert_eq!(cpu.pc(), 0x800C);

        assert_eq!(
            bus.write_log(),
            &[
                // ASL
                (0x0010, 0x81),
                (0x0010, 0x02),
                // ROL
                (0x0010, 0x02),
                (0x0010, 0x05),
                // LSR
                (0x0010, 0x05),
                (0x0010, 0x02),
                // ROR
                (0x0010, 0x02),
                (0x0010, 0x81),
            ]
        );
    }

    #[test]
    fn bit_absolute_reads_flags_from_memory() {
        let program = [OPCODE_BIT_ABSOLUTE, 0x34, 0x12];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.a = 0xFF;
        bus.write(0x1234, 0b0100_0000);

        assert_eq!(cpu.step(&mut bus), Ok(BIT_ABSOLUTE_CYCLES));

        assert_eq!(cpu.a(), 0xFF);
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_OVERFLOW));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn bit_and_beq_detects_inactive_bit() {
        let program = [
            // $8000: LDA #$01
            OPCODE_LDA_IMMEDIATE,
            0x01,
            // $8002: BIT $10
            OPCODE_BIT_ZERO_PAGE,
            0x10,
            // $8004: BEQ $800B
            OPCODE_BEQ,
            0x05,
            // $8006: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8008: JMP $800D
            OPCODE_JMP_ABSOLUTE,
            0x0D,
            0x80,
            // $800B: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
            // $800D: NOP
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // Bit 0 memory not active.
        bus.write(0x0010, 0x80);

        // LDA #$01
        cpu.step(&mut bus).expect("LDA should be successful");

        // BIT $10
        cpu.step(&mut bus).expect("BIT should be successful");

        assert_eq!(cpu.a(), 0x01);
        assert!(cpu.get_flag(FLAG_ZERO));

        // BEQ taken.
        cpu.step(&mut bus).expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x800B);

        // No matching bits path, so LDA #$22 is executed.
        cpu.step(&mut bus).expect("LDA target should be successful");

        assert_eq!(cpu.a(), 0x22);
        assert_eq!(cpu.pc(), 0x800D);
    }

    #[test]
    fn bit_and_bvs_can_check_sixth_bit_of_memory() {
        let program = [
            // $8000: LDA #$00
            OPCODE_LDA_IMMEDIATE,
            0x00,
            // $8002: BIT $10
            OPCODE_BIT_ZERO_PAGE,
            0x10,
            // $8004: BVS $8008
            OPCODE_BVS,
            0x02,
            // $8006: LDA #$11
            OPCODE_LDA_IMMEDIATE,
            0x11,
            // $8008: LDA #$22
            OPCODE_LDA_IMMEDIATE,
            0x22,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // Bit 6 active.
        bus.write(0x0010, 0x40);

        cpu.step(&mut bus).expect("LDA should be successful");

        cpu.step(&mut bus).expect("BIT should be successful");

        assert!(cpu.get_flag(FLAG_OVERFLOW));

        cpu.step(&mut bus).expect("BVS should be successful");

        assert_eq!(cpu.pc(), 0x8008);

        cpu.step(&mut bus).expect("LDA target should be successful");

        assert_eq!(cpu.a(), 0x22);
    }

    #[test]
    fn scheduler_can_advance_cpu_cycles_and_calculate_ppu_cycles() {
        let program = [
            // LDA #$42 → 2 cycle
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // NOP → 2 cycle
            OPCODE_NOP,
            // NOP → 2 cycle
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let mut scheduler = CycleScheduler::new();

        for _ in 0..3 {
            let cpu_cycles = cpu
                .step(&mut bus)
                .expect("instruction should be successful");

            scheduler.advance_cpu_cycles(&mut cpu, &mut bus, cpu_cycles);
        }

        assert_eq!(scheduler.total_cpu_cycles(), 6);

        assert_eq!(scheduler.total_ppu_cycles(), 18);

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn nmi_from_ppu_only_can_interrupt_cpu_after_one_instruction() {
        let program = [
            // LDA #$42 → 2 cycle
            OPCODE_LDA_IMMEDIATE,
            0x42,
            // LDA #$43 → 2 cycle
            OPCODE_LDA_IMMEDIATE,
            0x43,
            // NOP → 2 cycle
            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program_and_nmi_vector(&program, 0x9000);

        let mut scheduler = CycleScheduler::new();

        // Set PPU to 241,0
        for _ in 0..u64::from(crate::ppu::NTSC_DOTS_PER_SCANLINE) * 241 {
            bus.tick_ppu();
        }

        // Enable NMI in PPU control register.
        bus.write(0x2000, crate::ppu::CTRL_NMI_ENABLE);

        assert!(!bus.take_ppu_nmi_edge_pending());

        assert!(!bus.ppu().vblank_flag());

        let cpu_cycles = cpu.step(&mut bus).expect("LDA should be successful");

        scheduler.advance_cpu_cycles(&mut cpu, &mut bus, cpu_cycles);

        // Still not in interrupt state, because NMI is only triggered after the next instruction.
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu.pc(), 0x8002);

        // PPU position is now 241,6
        assert_eq!(bus.ppu().scanline(), 241);
        assert_eq!(bus.ppu().dot(), 6);

        assert!(bus.ppu().vblank_flag());

        // The NMI edge occurred during the previous instruction.
        // The CPU has latched the request, but has not serviced it yet.
        assert!(cpu.nmi_pending());

        // At the next instruction boundary, the CPU services NMI
        // before fetching the next opcode.
        let cpu_cycles = cpu.step(&mut bus).expect("NMI should be successful");

        scheduler.advance_cpu_cycles(&mut cpu, &mut bus, cpu_cycles);

        assert_eq!(scheduler.total_cpu_cycles(), 9);
        assert_eq!(scheduler.total_ppu_cycles(), 27);

        assert_eq!(cpu.pc(), 0x9000);
        assert_eq!(cpu.a(), 0x42);
        assert_eq!(cpu_cycles, NMI_CYCLES); // NMI takes 7 cycles to process.

        // NMI is now cleared after being serviced, but NMI line is still asserted in PPU.
        assert!(!cpu.nmi_pending());
        assert!(bus.ppu().nmi_line_asserted());
    }

    #[test]
    fn sta_can_write_ppuctrl() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x80, OPCODE_STA_ABSOLUTE, 0x00, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let cycles = cpu.step(&mut bus).expect("LDA should be successful");
        assert_eq!(cycles, LDA_IMMEDIATE_CYCLES);
        assert_eq!(cpu.a(), 0x80);

        let cycles = cpu.step(&mut bus).expect("STA should be successful");
        assert_eq!(cycles, STA_ABSOLUTE_CYCLES);

        // Must be checked by ctrl itself, not by bus.read, because PPUCTRL is write-only
        assert_eq!(bus.ppu().ctrl(), 0x80);
        assert!(bus.ppu().nmi_enabled());
    }

    #[test]
    fn cpu_can_write_oamaddr_and_oamdata() {
        let program = [
            // LDA #$50; STA $2003: select OAM address $50.
            OPCODE_LDA_IMMEDIATE,
            0x50,
            OPCODE_STA_ABSOLUTE,
            0x03,
            0x20,

            // LDA #$34; STA $2004: write OAM[$50].
            OPCODE_LDA_IMMEDIATE,
            0x34,
            OPCODE_STA_ABSOLUTE,
            0x04,
            0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("CPU OAM write access should succeed");
        }

        assert_eq!(bus.ppu().oam_byte(0x50), 0x34);
        assert_eq!(bus.ppu().oam_addr(), 0x51);
    }

    #[test]
    fn cpu_can_read_oamdata_without_incrementing_oamaddr() {
        let program = [
            // Select OAM address $50 and write OAM[$50] = $34.
            OPCODE_LDA_IMMEDIATE,
            0x50,
            OPCODE_STA_ABSOLUTE,
            0x03,
            0x20,
            OPCODE_LDA_IMMEDIATE,
            0x34,
            OPCODE_STA_ABSOLUTE,
            0x04,
            0x20,

            // Select $50 again, then read OAMDATA.
            OPCODE_LDA_IMMEDIATE,
            0x50,
            OPCODE_STA_ABSOLUTE,
            0x03,
            0x20,
            OPCODE_LDA_ABSOLUTE,
            0x04,
            0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..7 {
            cpu.step(&mut bus)
                .expect("CPU OAM read access should succeed");
        }

        assert_eq!(cpu.a(), 0x34);
        assert_eq!(bus.ppu().oam_addr(), 0x50);
    }

    #[test]
    fn cpu_sta_4014_creates_dma_request_consumed_by_scheduler() {
        let program = [
            // LDA #$40; STA $2003: set the initial OAM address.
            OPCODE_LDA_IMMEDIATE,
            0x40,
            OPCODE_STA_ABSOLUTE,
            0x03,
            0x20,

            // LDA #$02; STA $4014: request DMA from CPU page $02.
            OPCODE_LDA_IMMEDIATE,
            0x02,
            OPCODE_STA_ABSOLUTE,
            0x14,
            0x40,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);
        let mut scheduler = CycleScheduler::new();

        bus.write(0x0200, 0x11);
        bus.write(0x0201, 0x22);
        bus.write(0x0202, 0x20);
        bus.write(0x0203, 0x44);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("CPU DMA setup instructions should succeed");
        }

        let dma_cpu_cycles = scheduler
            .run_pending_oam_dma(
                &mut cpu,
                &mut bus,
            )
            .expect("STA $4014 should create an OAM DMA request");

        assert!(
            dma_cpu_cycles == 513
                || dma_cpu_cycles == 514
        );

        assert_eq!(bus.ppu().oam_byte(0x40), 0x11);
        assert_eq!(bus.ppu().oam_byte(0x41), 0x22);
        assert_eq!(bus.ppu().oam_byte(0x42), 0x20);
        assert_eq!(bus.ppu().oam_byte(0x43), 0x44);
        assert_eq!(bus.ppu().oam_addr(), 0x40);
    }

    #[test]
    fn cpu_can_read_vblank_in_ppustatus() {
        let program = [OPCODE_LDA_ABSOLUTE, 0x02, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // Set PPU to 241,2
        let ticks = u64::from(crate::ppu::NTSC_DOTS_PER_SCANLINE) * 241 + 2;

        for _ in 0..ticks {
            bus.tick_ppu();
        }

        assert!(bus.ppu().vblank_flag());
        let cycles = cpu.step(&mut bus).expect("LDA should be successful");
        assert_eq!(cycles, LDA_ABSOLUTE_CYCLES);

        // The vblank flag is disabled because read side effect from PPU status register.
        assert!(!bus.ppu().vblank_flag());
        assert!(cpu.a() & 0x80 != 0);
    }

    #[test]
    fn sta_ppuctrl_enable_in_vblank_can_trigger_ppu_edge() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x80, OPCODE_STA_ABSOLUTE, 0x00, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        // Set PPU to 241,2
        let ticks = u64::from(crate::ppu::NTSC_DOTS_PER_SCANLINE) * 241 + 2;

        for _ in 0..ticks {
            bus.tick_ppu();
        }

        assert!(bus.ppu().vblank_flag());
        assert!(!bus.take_ppu_nmi_edge_pending());

        let cycles = cpu.step(&mut bus).expect("LDA should be successful");
        assert_eq!(cycles, LDA_IMMEDIATE_CYCLES);
        assert_eq!(cpu.a(), 0x80);

        let cycles = cpu.step(&mut bus).expect("STA should be successful");
        assert_eq!(cycles, STA_ABSOLUTE_CYCLES);

        assert!(bus.take_ppu_nmi_edge_pending());
    }

    #[test]
    fn sta_absolute_can_write_ppumask() {
        let program = [OPCODE_LDA_IMMEDIATE, 0x18, OPCODE_STA_ABSOLUTE, 0x01, 0x20];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        cpu.step(&mut bus).expect("LDA should be successful");

        cpu.step(&mut bus).expect("STA $2001 should be successful");

        assert_eq!(bus.ppu().mask(), 0x18);

        assert!(bus.ppu().rendering_enabled());
    }

    #[test]
    fn sta_2000_changes_t_nametable_bits() {
        let program = [
            // LDA #$03
            OPCODE_LDA_IMMEDIATE,
            0x03,

            // STA $2000
            OPCODE_STA_ABSOLUTE,
            0x00,
            0x20,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(
                &program,
            );

        cpu.step(&mut bus)
            .expect(
                "LDA should be successful",
            );

        cpu.step(&mut bus)
            .expect(
                "STA $2000 should be successful",
            );

        assert_eq!(
            bus.ppu()
                .temporary_nametable(),
            3
        );

       assert_eq!(
            bus.ppu()
                .temporary_nametable(),
            3
        );
    }

    #[test]
    fn lda_ppudata_uses_delayed_read_buffer_and_increments_v() {
        let program = [
            OPCODE_LDA_IMMEDIATE, 0x20,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_ABSOLUTE, 0x07, 0x20,
            OPCODE_LDA_ABSOLUTE, 0x07, 0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);
        bus.ppu_memory_write(0x2000, 0x42);

        for _ in 0..5 {
            cpu.step(&mut bus)
                .expect("PPUDATA read setup should be successful");
        }

        assert_eq!(cpu.a(), 0);
        assert_eq!(bus.ppu().data_read_buffer(), 0x42);
        assert_eq!(bus.ppu().current_vram_address(), 0x2001);

        cpu.step(&mut bus)
            .expect("Second PPUDATA read should be successful");

        assert_eq!(cpu.a(), 0x42);
        assert_eq!(bus.ppu().current_vram_address(), 0x2002);
    }

    #[test]
    fn lda_ppudata_palette_read_is_direct_and_refreshes_shadow_buffer() {
        let program = [
            OPCODE_LDA_IMMEDIATE, 0x3F,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_ABSOLUTE, 0x07, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x20,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_ABSOLUTE, 0x07, 0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);
        bus.ppu_memory_write(0x3F00, 0x09);
        bus.ppu_memory_write(0x2F00, 0x77);

        for _ in 0..5 {
            cpu.step(&mut bus)
                .expect("Palette PPUDATA setup should be successful");
        }

        assert_eq!(cpu.a(), 0x09);
        assert_eq!(bus.ppu().data_read_buffer(), 0x77);
        assert_eq!(bus.ppu().current_vram_address(), 0x3F01);

        for _ in 0..5 {
            cpu.step(&mut bus)
                .expect("Shadow PPUDATA setup should be successful");
        }

        cpu.step(&mut bus)
            .expect("Normal PPUDATA read should be successful");

        assert_eq!(cpu.a(), 0x77);
    }

    #[test]
    fn sta_ppudata_writes_memory_and_increments_v() {
        let program = [
            OPCODE_LDA_IMMEDIATE, 0x20,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0xAA,
            OPCODE_STA_ABSOLUTE, 0x07, 0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..6 {
            cpu.step(&mut bus)
                .expect("PPUDATA write should be successful");
        }

        assert_eq!(bus.ppu_memory_read(0x2000), 0xAA);
        assert_eq!(bus.ppu().current_vram_address(), 0x2001);
        assert_eq!(bus.ppu().data_read_buffer(), 0);
    }

    #[test]
    fn sta_ppudata_palette_write_masks_value_without_changing_read_buffer() {
        let program = [
            OPCODE_LDA_IMMEDIATE, 0x3F,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0xFF,
            OPCODE_STA_ABSOLUTE, 0x07, 0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        for _ in 0..6 {
            cpu.step(&mut bus)
                .expect("Palette PPUDATA write should be successful");
        }

        assert_eq!(bus.ppu_memory_read(0x3F00), 0x3F);
        assert_eq!(bus.ppu().current_vram_address(), 0x3F01);
        assert_eq!(bus.ppu().data_read_buffer(), 0);
    }

    #[test]
    fn cpu_ppudata_access_uses_register_mirroring() {
        let program = [
            OPCODE_LDA_IMMEDIATE, 0x20,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x00,
            OPCODE_STA_ABSOLUTE, 0x06, 0x20,
            OPCODE_LDA_IMMEDIATE, 0x5A,
            OPCODE_STA_ABSOLUTE, 0x0F, 0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);
        cpu.step(&mut bus).expect("LDA high address should succeed");
        cpu.step(&mut bus).expect("STA high address should succeed");
        cpu.step(&mut bus).expect("LDA low address should succeed");
        cpu.step(&mut bus).expect("STA low address should succeed");
        cpu.step(&mut bus).expect("LDA value should succeed");
        cpu.step(&mut bus).expect("Mirrored PPUDATA write should succeed");

        assert_eq!(bus.ppu_memory_read(0x2000), 0x5A);
    }

    #[test]
    fn cpu_can_write_two_ppuscroll_values() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x25,

            OPCODE_STA_ABSOLUTE,
            0x05,
            0x20,

            OPCODE_LDA_IMMEDIATE,
            0xA6,

            OPCODE_STA_ABSOLUTE,
            0x05,
            0x20,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(
                &program,
            );

        cpu.step(&mut bus)
            .expect(
                "LDA should be successful",
            );

        cpu.step(&mut bus)
            .expect(
                "STA should be successful",
            );

        assert_eq!(
            bus.ppu()
                .temporary_coarse_x(),
            4
        );

        assert_eq!(
            bus.ppu()
                .fine_x_scroll(),
            5
        );

        assert!(
            bus.ppu()
                .write_toggle_is_second()
        );

        cpu.step(&mut bus)
            .expect(
                "LDA should be successful",
            );

        cpu.step(&mut bus)
            .expect(
                "STA should be successful",
            );

        assert_eq!(
            bus.ppu()
                .temporary_coarse_y(),
            20
        );

        assert_eq!(
            bus.ppu()
                .temporary_fine_y(),
            6
        );

        assert!(
            !bus.ppu()
                .write_toggle_is_second()
        );

    }

    #[test]
    fn lda_ppustatus_resets_w_before_next_ppuscroll_first_write() {
        let program = [
            // LDA #$25; STA $2005: first horizontal scroll write.
            OPCODE_LDA_IMMEDIATE,
            0x25,
            OPCODE_STA_ABSOLUTE,
            0x05,
            0x20,

            // LDA $2002: reading PPUSTATUS resets the shared w toggle.
            OPCODE_LDA_ABSOLUTE,
            0x02,
            0x20,

            // LDA #$12; STA $2005: this must be a new first write.
            OPCODE_LDA_IMMEDIATE,
            0x12,
            OPCODE_STA_ABSOLUTE,
            0x05,
            0x20,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        for _ in 0..5 {
            cpu.step(&mut bus)
                .expect("PPU scroll test instruction should succeed");
        }

        assert_eq!(bus.ppu().temporary_coarse_x(), 2);
        assert_eq!(bus.ppu().fine_x_scroll(), 2);

        // The last STA was treated as the first PPUSCROLL write.
        assert!(bus.ppu().write_toggle_is_second());
    }

    #[test]
    fn cpu_can_write_two_ppuaddr_values_to_set_vram_address() {
        let program = [
            // LDA #$3F; STA $2006: write the high byte.
            OPCODE_LDA_IMMEDIATE,
            0x3F,
            OPCODE_STA_ABSOLUTE,
            0x06,
            0x20,

            // LDA #$10; STA $2006: write the low byte.
            OPCODE_LDA_IMMEDIATE,
            0x10,
            OPCODE_STA_ABSOLUTE,
            0x06,
            0x20,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        for _ in 0..4 {
            cpu.step(&mut bus)
                .expect("PPUADDR instruction should successful");
        }

        assert_eq!(bus.ppu().temporary_vram_address(), 0x3F10);
        assert_eq!(bus.ppu().current_vram_address(), 0x3F10);
        assert!(!bus.ppu().write_toggle_is_second());
    }


}
