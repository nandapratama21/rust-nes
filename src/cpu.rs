use std::fmt;

use crate::bus::CpuBus;

pub const NMI_VECTOR: u16 = 0xFFFA;
pub const RESET_VECTOR: u16 = 0xFFFC;
pub const IRQ_BRK_VECTOR: u16 = 0xFFFE;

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

const OPCODE_STA_ABSOLUTE: u8 = 0x8D;
const STA_ABSOLUTE_CYCLES: u8 = 4;

const OPCODE_LDX_IMMEDIATE: u8 = 0xA2;
const LDX_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_LDY_IMMEDIATE: u8 = 0xA0;
const LDY_IMMEDIATE_CYCLES: u8 = 2;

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

const OPCODE_CPX_IMMEDIATE: u8 = 0xE0;
const CPX_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_CPY_IMMEDIATE: u8 = 0xC0;
const CPY_IMMEDIATE_CYCLES: u8 = 2;

const OPCODE_BNE: u8 = 0xD0;
const OPCODE_BEQ: u8 = 0xF0;

const BRANCH_BASE_CYCLES: u8 = 2;
const BRANCH_TAKEN_EXTRA_CYCLES: u8 = 1;
const BRANCH_PAGE_CROSS_EXTRA_CYCLES: u8 = 1;

const OPCODE_JMP_ABSOLUTE: u8 = 0x4C;
const JMP_ABSOLUTE_CYCLES: u8 = 3;

pub const FLAG_CARRY: u8 = 0b0000_0001;
pub const FLAG_ZERO: u8 = 0b0000_0010;
pub const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100;

// The decimal mode flag not used in CPU 2A03, but still present in the status register
pub const FLAG_DECIMAL: u8 = 0b0000_1000;

pub const FLAG_BREAK: u8 = 0b0001_0000;
pub const FLAG_UNUSED: u8 = 0b0010_0000;
pub const FLAG_OVERFLOW: u8 = 0b0100_0000;
pub const FLAG_NEGATIVE: u8 = 0b1000_0000;

pub const RESET_STACK_POINTER: u8 = 0xFD;
pub const RESET_STATUS: u8 = FLAG_INTERRUPT_DISABLE | FLAG_UNUSED;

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
    status: u8,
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

    pub fn reset(&mut self, bus: &mut CpuBus) {
        self.a = 0;
        self.x = 0;
        self.y = 0;

        self.sp = RESET_STACK_POINTER;
        self.status = RESET_STATUS;

        self.pc = Self::read_u16(bus, RESET_VECTOR);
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

    fn absolute_address(&mut self, bus: &mut CpuBus) -> u16 {
        self.fetch_u16(bus)
    }

    fn fetch_u16(&mut self, bus: &mut CpuBus) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        let high = u16::from(self.fetch_byte(bus));

        low | (high << 8)
    }

    fn stack_address(&self) -> u16 {
        STACK_BASE + u16::from(self.sp)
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

    fn sta(&mut self, bus: &mut CpuBus, address: u16) {
        bus.write(address, self.a);
    }

    fn inx(&mut self) {
        self.x = self.x.wrapping_add(1);
        self.update_zero_and_negative_flags(self.x);
    }

    fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        self.update_zero_and_negative_flags(self.y);
    }

    fn dex(&mut self) {
        self.x = self.x.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.x);
    }

    fn dey(&mut self) {
        self.y = self.y.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.y);
    }

    fn compare(
        &mut self,
        register: u8,
        value: u8,
    ) {
        let result = register.wrapping_sub(value);

        // Carry = 1 means no borrow
        self.set_flag(
            FLAG_CARRY,
            register >= value,
        );

        self.set_flag(
            FLAG_ZERO,
            register == value,
        );

        self.set_flag(
            FLAG_NEGATIVE,
            result & 0x80 != 0,
        );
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

    fn page_crossed(
        first: u16,
        second: u16,
    ) -> bool {
        first & 0xFF00 != second & 0xFF00
    }

    fn relative_offset(
        &mut self,
        bus: &mut CpuBus,
    ) -> i8 {
        self.fetch_byte(bus) as i8
    }


    fn branch_relative(
        &mut self,
        condition: bool,
        offset: i8,
    ) -> u8 {
        if !condition {
            return BRANCH_BASE_CYCLES;
        }

        // PC already points to the byte after the branch opcode and offset.
        // The branch target is calculated from this address, not from the
        // opcode or operand address.
        let previous_pc = self.pc;

        // target address = address after the operand + signed offset
        self.pc = self
            .pc
            .wrapping_add_signed(i16::from(offset));

        let mut cycles =
            BRANCH_BASE_CYCLES
            + BRANCH_TAKEN_EXTRA_CYCLES;

        if Self::page_crossed(previous_pc, self.pc) {
            cycles += BRANCH_PAGE_CROSS_EXTRA_CYCLES;
        }

        cycles
    }

    fn jmp(&mut self, address: u16) {
        self.pc = address;
    }


    pub fn step(&mut self, bus: &mut CpuBus) -> Result<u8, CpuError> {
        let opcode_address = self.pc;
        let opcode = self.fetch_byte(bus);

        match opcode {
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

            OPCODE_LDY_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);

                self.ldy(value);

                Ok(LDY_IMMEDIATE_CYCLES)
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

            OPCODE_CPX_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.cpx(value);

                Ok(CPX_IMMEDIATE_CYCLES)
            }

            OPCODE_CPY_IMMEDIATE => {
                let value = self.read_immediate_operand(bus);
                self.cpy(value);

                Ok(CPY_IMMEDIATE_CYCLES)
            }

            OPCODE_BNE => {
                let offset =
                    self.relative_offset(bus);

                let condition =
                    !self.get_flag(FLAG_ZERO);

                Ok(self.branch_relative(
                    condition,
                    offset,
                ))
            }

            OPCODE_BEQ => {
                let offset =
                    self.relative_offset(bus);

                let condition =
                    self.get_flag(FLAG_ZERO);

                Ok(self.branch_relative(
                    condition,
                    offset,
                ))
            }

            OPCODE_JMP_ABSOLUTE => {
                let address =
                    self.absolute_address(bus);

                self.jmp(address);

                Ok(JMP_ABSOLUTE_CYCLES)
            }

            _ => {
                self.pc = opcode_address;

                Err(CpuError::UnsupportedOpcode {
                    opcode,
                    address: opcode_address,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bus::CpuBus;
    use crate::cartridge::{
        CHR_ROM_BANK_SIZE, INES_HEADER_SIZE, PRG_ROM_BANK_SIZE, parse_cartridge,
    };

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

        let reset_vector_prg_index = (usize::from(RESET_VECTOR) - 0x8000) % PRG_ROM_BANK_SIZE;

        let reset_vector_index = prg_start + reset_vector_prg_index;

        rom[reset_vector_index] = reset_address as u8;
        rom[reset_vector_index + 1] = (reset_address >> 8) as u8;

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

        let reset_vector_prg_index = usize::from(RESET_VECTOR) - 0x8000;

        let reset_vector_index = prg_start + reset_vector_prg_index;

        rom[reset_vector_index] = reset_address as u8;
        rom[reset_vector_index + 1] = (reset_address >> 8) as u8;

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

    fn build_cpu_with_program(program: &[u8]) -> (Cpu, CpuBus) {
        assert!(
            program.len() <= PRG_ROM_BANK_SIZE - 6,
            "test program should not overwrite CPU vector area"
        );

        let mut rom = build_nrom_16k_rom_with_reset_vector(0x8000);

        let program_start = INES_HEADER_SIZE;
        let program_end = program_start + program.len();

        rom[program_start..program_end].copy_from_slice(program);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        let mut bus = CpuBus::new(cartridge);
        let mut cpu = Cpu::new();

        cpu.reset(&mut bus);

        (cpu, bus)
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

        let cycles = cpu.step(&mut bus).expect("NOP should be successful");

        assert_eq!(cycles, NOP_CYCLES);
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
        let program = [0x69, 0x42];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        let result = cpu.step(&mut bus);

        assert_eq!(
            result,
            Err(CpuError::UnsupportedOpcode {
                opcode: 0x69,
                address: 0x8000,
            })
        );

        assert_eq!(cpu.pc(), 0x8000);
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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cycles, LDA_IMMEDIATE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cycles, LDA_IMMEDIATE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDA immediate should be successful");

        assert_eq!(cycles, LDA_IMMEDIATE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDA zero page should be successful");

        assert_eq!(cycles, LDA_ZERO_PAGE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDA absolute should be successful");

        assert_eq!(cycles, LDA_ABSOLUTE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDX immediate should be successful");

        assert_eq!(cycles, LDX_IMMEDIATE_CYCLES);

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

        let cycles = cpu
            .step(&mut bus)
            .expect("LDY immediate should be successful");

        assert_eq!(cycles, LDY_IMMEDIATE_CYCLES);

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

        let mut total_cycles = 0u32;

        for _ in 0..7 {
            let cycles = cpu
                .step(&mut bus)
                .expect("instruction should be successful");

            total_cycles += u32::from(cycles);
        }

        assert_eq!(total_cycles, 14);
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
    fn cmp_immediate_sets_carry_and_zero_for_equal_values() {
        let program = [
            OPCODE_LDA_IMMEDIATE,
            0x42,
            OPCODE_CMP_IMMEDIATE,
            0x42,
        ];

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

        cpu.status |=
            FLAG_DECIMAL
            | FLAG_OVERFLOW;

        let preserved_mask =
            !(FLAG_CARRY | FLAG_ZERO | FLAG_NEGATIVE);

        let status_before =
            cpu.status() & preserved_mask;

        cpu.ldx(0x03);
        cpu.cpx(0x05);

        let status_after =
            cpu.status() & preserved_mask;

        assert_eq!(
            status_after,
            status_before
        );

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cpx_immediate_clears_carry_and_sets_negative_when_x_is_less() {
        let program = [
            OPCODE_LDX_IMMEDIATE,
            0x10,
            OPCODE_CPX_IMMEDIATE,
            0x20,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDX_IMMEDIATE_CYCLES));
        assert_eq!(cpu.step(&mut bus), Ok(CPX_IMMEDIATE_CYCLES));

        assert!(!cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn cpy_immediate_sets_carry_when_y_is_greater() {
        let program = [
            OPCODE_LDY_IMMEDIATE,
            0x20,
            OPCODE_CPY_IMMEDIATE,
            0x10,
        ];

        let (mut cpu, mut bus) = build_cpu_with_program(&program);

        assert_eq!(cpu.step(&mut bus), Ok(LDY_IMMEDIATE_CYCLES));
        assert_eq!(cpu.step(&mut bus), Ok(CPY_IMMEDIATE_CYCLES));

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(!cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));
    }

    #[test]
    fn relative_offset_read_byte_as_i8() {
        let program = [
            0x7F,
            0x80,
            0xFB,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        assert_eq!(
            cpu.relative_offset(&mut bus),
            127
        );

        assert_eq!(
            cpu.relative_offset(&mut bus),
            -128
        );

        assert_eq!(
            cpu.relative_offset(&mut bus),
            -5
        );

        assert_eq!(cpu.pc(), 0x8003);
    }

    #[test]
    fn branch_not_taken_does_not_change_pc() {
        let (mut cpu, _bus) =
            build_cpu_with_program(&[]);

        cpu.pc = 0x8123;

        let cycles =
            cpu.branch_relative(false, -5);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8123);
    }

    #[test]
    fn branch_taken_jumps_forward() {
        let (mut cpu, _bus) =
            build_cpu_with_program(&[]);

        cpu.pc = 0x8002;

        let cycles =
            cpu.branch_relative(true, 5);

        assert_eq!(cpu.pc(), 0x8007);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
        );
    }

    #[test]
    fn branch_taken_jumps_backward() {
        let (mut cpu, _bus) =
            build_cpu_with_program(&[]);

        cpu.pc = 0x8007;

        let cycles =
            cpu.branch_relative(true, -5);

        assert_eq!(cpu.pc(), 0x8002);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
        );
    }

    #[test]
    fn branch_taken_jumps_forward_across_page_boundary() {
        let (mut cpu, _bus) =
            build_cpu_with_program(&[]);

        cpu.pc = 0x80FF;

        let cycles =
            cpu.branch_relative(true, 1);

        assert_eq!(cpu.pc(), 0x8100);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
                + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
    }

    #[test]
    fn bne_does_not_branch_when_zero_flag_is_set() {
        let program = [
            OPCODE_BNE,
            0x7F,

            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, true);

        let status_before = cpu.status();

        let cycles = cpu
            .step(&mut bus)
            .expect("BNE should be successful");

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn bne_branch_forward_when_zero_flag_not_set() {
        let program = [
            OPCODE_BNE,
            0x02,

            OPCODE_NOP,
            OPCODE_NOP,

            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, false);

        let cycles = cpu
            .step(&mut bus)
            .expect("BNE should be successful");

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn bne_branch_backward_when_zero_flag_not_set() {
        let program = [
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_NOP,
            OPCODE_BNE,
            0xFB,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.pc = 0x8005;
        cpu.set_flag(FLAG_ZERO, false);

        let cycles = cpu
            .step(&mut bus)
            .expect("BNE should be successful");

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8002);
        assert!(!cpu.get_flag(FLAG_ZERO));
    }

    #[test]
    fn bne_branch_uses_four_cycles_when_page_crossed() {
        let mut program =
            vec![OPCODE_NOP; 0x100];

        program[0xFE] = OPCODE_BNE;
        program[0xFF] = 0xFE;

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.pc = 0x80FE;
        cpu.set_flag(FLAG_ZERO, false);

        let cycles = cpu
            .step(&mut bus)
            .expect("BNE should be successful");

        assert_eq!(cpu.pc(), 0x80FE);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
                + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
    }

    #[test]
    fn beq_branches_when_zero_flag_is_set() {
        let program = [
            OPCODE_BEQ,
            0x02,

            OPCODE_NOP,
            OPCODE_NOP,

            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, true);

        let cycles = cpu
            .step(&mut bus)
            .expect("BEQ should be successful");

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8004);
    }

    #[test]
    fn beq_does_not_branch_when_zero_flag_is_clear() {
        let program = [
            OPCODE_BEQ,
            0x7F,

            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.set_flag(FLAG_ZERO, false);

        let status_before = cpu.status();

        let cycles = cpu
            .step(&mut bus)
            .expect("BEQ should be successful");

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8002);
        assert_eq!(cpu.status(), status_before);
    }

    #[test]
    fn beq_branch_uses_four_cycles_when_page_crossed() {
        let mut program =
            vec![OPCODE_NOP; 0x100];

        program[0xFE] = OPCODE_BEQ;
        program[0xFF] = 0xFE;

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.pc = 0x80FE;
        cpu.set_flag(FLAG_ZERO, true);

        let cycles = cpu
            .step(&mut bus)
            .expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x80FE);

        assert_eq!(
            cycles,
            BRANCH_BASE_CYCLES
                + BRANCH_TAKEN_EXTRA_CYCLES
                + BRANCH_PAGE_CROSS_EXTRA_CYCLES
        );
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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        let mut total_cycles = 0u32;

        for _ in 0..16 {
            let cycles = cpu
                .step(&mut bus)
                .expect("loop instruction should be successful");

            total_cycles += u32::from(cycles);
        }

        assert_eq!(total_cycles, 36);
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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.step(&mut bus)
            .expect("LDX should be successful");

        cpu.step(&mut bus)
            .expect("CPX should be successful");

        let status_after_cpx = cpu.status();

        assert!(cpu.get_flag(FLAG_CARRY));
        assert!(cpu.get_flag(FLAG_ZERO));
        assert!(!cpu.get_flag(FLAG_NEGATIVE));

        cpu.step(&mut bus)
            .expect("BNE should be successful");

        assert_eq!(
            cpu.status(),
            status_after_cpx
        );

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
    fn jmp_absolute_jumps_to_target_address() {
        let program = [
            OPCODE_JMP_ABSOLUTE,
            0x05,
            0x80,

            OPCODE_NOP,
            OPCODE_NOP,

            OPCODE_NOP,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        let cycles = cpu
            .step(&mut bus)
            .expect("JMP absolute should be successful");

        assert_eq!(
            cycles,
            JMP_ABSOLUTE_CYCLES
        );

        assert_eq!(cpu.pc(), 0x8005);
    }

    #[test]
    fn jmp_absolute_should_not_have_page_crossing_penalty() {
        let program = [
            OPCODE_JMP_ABSOLUTE,
            0x00,
            0x81,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        let cycles = cpu
            .step(&mut bus)
            .expect("JMP absolute should be successful");

        assert_eq!(cpu.pc(), 0x8100);

        assert_eq!(
            cycles,
            JMP_ABSOLUTE_CYCLES
        );
    }

    #[test]
    fn jmp_absolute_only_changes_program_counter() {
        let program = [
            OPCODE_JMP_ABSOLUTE,
            0x34,
            0x12,
        ];

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        cpu.lda(0x42);
        cpu.ldx(0x11);
        cpu.ldy(0x22);

        cpu.status |=
            FLAG_CARRY
            | FLAG_ZERO
            | FLAG_NEGATIVE
            | FLAG_OVERFLOW;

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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        // LDX #$05
        cpu.step(&mut bus)
            .expect("LDX should be successful");

        // CPX #$05
        cpu.step(&mut bus)
            .expect("CPX should be successful");

        assert!(cpu.get_flag(FLAG_ZERO));

        // BEQ $800B
        cpu.step(&mut bus)
            .expect("BEQ should be successful");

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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        // LDX #$04
        cpu.step(&mut bus)
            .expect("LDX should be successful");

        // CPX #$05
        cpu.step(&mut bus)
            .expect("CPX should be successful");

        assert!(!cpu.get_flag(FLAG_ZERO));

        // BEQ tidak diambil.
        cpu.step(&mut bus)
            .expect("BEQ should be successful");

        assert_eq!(cpu.pc(), 0x8006);

        // LDA #$11
        cpu.step(&mut bus)
            .expect("LDA in not equal branch should be successful");

        assert_eq!(cpu.a(), 0x11);
        assert_eq!(cpu.pc(), 0x8008);

        // JMP end
        cpu.step(&mut bus)
            .expect("JMP should be successful");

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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        let mut total_cycles = 0u32;

        for _ in 0..4 {
            total_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cycles, 9);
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

        let (mut cpu, mut bus) =
            build_cpu_with_program(&program);

        let mut total_cycles = 0u32;

        for _ in 0..5 {
            total_cycles += u32::from(
                cpu.step(&mut bus)
                    .expect("instruction should be successful"),
            );
        }

        assert_eq!(total_cycles, 11);
        assert_eq!(cpu.a(), 0x11);
        assert_eq!(cpu.pc(), 0x800D);
    }

}
