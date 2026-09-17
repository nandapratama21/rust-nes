use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use crate::mapper::{Mapper, MapperError};

pub const INES_HEADER_SIZE: usize = 16;
pub const PRG_ROM_BANK_SIZE: usize = 16 * 1024;
pub const CHR_ROM_BANK_SIZE: usize = 8 * 1024;
pub const TRAINER_SIZE: usize = 512;
pub const DEFAULT_CHR_RAM_SIZE: usize = 8 * 1024;

// The iNES file format starts with a 16-byte header, which begins with the ASCII characters "NES" followed by a DOS end-of-file marker (0x1A).
const INES_MAGIC: [u8; 4] = [0x4E, 0x45, 0x53, 0x1A];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    FourScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderParseError {
    InvalidMagic,
    Nes2FormatUnsupported,
}

impl fmt::Display for HeaderParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => {
                write!(formatter, "Invalid iNES header")
            }

            Self::Nes2FormatUnsupported => {
                write!(formatter, "NES 2.0 format is not supported")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpuWriteResult {
    Written,
    ReadOnly,
    Unmapped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InesHeader {
    pub prg_rom_banks: u8,
    pub chr_rom_banks: u8,
    pub mapper_id: u8,
    pub mirroring: Mirroring,
    pub has_battery_backed_ram: bool,
    pub has_trainer: bool,
}

impl InesHeader {
    pub fn prg_rom_size(&self) -> usize {
        self.prg_rom_banks as usize * PRG_ROM_BANK_SIZE
    }

    pub fn chr_rom_size(&self) -> usize {
        self.chr_rom_banks as usize * CHR_ROM_BANK_SIZE
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Cartridge {
    header: InesHeader,
    mapper: Mapper,
    trainer: Option<Vec<u8>>,
    prg_rom: Vec<u8>,
    chr_memory: Vec<u8>,
    chr_is_ram: bool,
}

impl Cartridge {
    pub fn header(&self) -> &InesHeader {
        &self.header
    }
    
    pub fn mirroring(
        &self,
    ) -> Mirroring {
        self.header.mirroring
    }

    pub fn trainer(&self) -> Option<&[u8]> {
        // remember this is borrow despite not explicitly written & in front of self.trainer,
        // because Option::as_deref() returns an Option<&T> from an Option<T>
        self.trainer.as_deref()
    }

    pub fn prg_rom(&self) -> &[u8] {
        &self.prg_rom
    }

    pub fn chr_memory(&self) -> &[u8] {
        &self.chr_memory
    }

    pub fn chr_is_ram(&self) -> bool {
        self.chr_is_ram
    }

    pub fn cpu_read(&self, address: u16) -> Option<u8> {
        let prg_index = self.mapper.map_cpu_read(address)?;

        self.prg_rom.get(prg_index).copied()
    }

    pub fn ppu_read(&self, address: u16) -> Option<u8> {
        let chr_index = self.mapper.map_ppu_read(address)?;

        self.chr_memory.get(chr_index).copied()
    }

    pub fn ppu_write(&mut self, address: u16, value: u8) -> PpuWriteResult {
        let Some(chr_index) = self.mapper.map_ppu_write(address) else {
            return PpuWriteResult::Unmapped;
        };

        if !self.chr_is_ram {
            return PpuWriteResult::ReadOnly;
        }

        let Some(chr_byte) = self.chr_memory.get_mut(chr_index) else {
            return PpuWriteResult::Unmapped;
        };

        // this is not copy, but change the value of the byte in the vector
        *chr_byte = value;

        PpuWriteResult::Written
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CartridgeParseError {
    HeaderTooShort {
        actual: usize,
    },

    InvalidHeader(HeaderParseError),

    MissingPrgRom,

    InvalidMapper(MapperError),

    RomDataTooShort {
        expected_at_least: usize,
        actual: usize,
    },
}

impl fmt::Display for CartridgeParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeaderTooShort { actual } => {
                write!(
                    formatter,
                    "file is too short for iNES header: \
                     need at least {INES_HEADER_SIZE} bytes, \
                     but only {actual} bytes available"
                )
            }

            Self::InvalidMapper(error) => {
                write!(formatter, "failed to create mapper: {error}")
            }

            Self::InvalidHeader(error) => {
                write!(formatter, "{error}")
            }

            Self::MissingPrgRom => {
                write!(formatter, "cartridge does not have PRG-ROM")
            }

            Self::RomDataTooShort {
                expected_at_least,
                actual,
            } => {
                write!(
                    formatter,
                    "data ROM is incomplete: \
                     need at least {expected_at_least} bytes, \
                     but only {actual} bytes available"
                )
            }
        }
    }
}

impl From<HeaderParseError> for CartridgeParseError {
    fn from(error: HeaderParseError) -> Self {
        Self::InvalidHeader(error)
    }
}

impl From<MapperError> for CartridgeParseError {
    fn from(error: MapperError) -> Self {
        Self::InvalidMapper(error)
    }
}

pub fn has_valid_ines_header(bytes: &[u8]) -> bool {
    bytes.len() >= INES_HEADER_SIZE && bytes.starts_with(&INES_MAGIC)
}

pub fn parse_ines_header(header: &[u8; INES_HEADER_SIZE]) -> Result<InesHeader, HeaderParseError> {
    if !has_valid_ines_header(header) {
        return Err(HeaderParseError::InvalidMagic);
    }

    let flags6 = header[6];
    let flags7 = header[7];

    let uses_nes2_marker = flags7 & 0x0C == 0x08;

    if uses_nes2_marker {
        return Err(HeaderParseError::Nes2FormatUnsupported);
    }

    let mirroring = if flags6 & 0x08 != 0 {
        Mirroring::FourScreen
    } else if flags6 & 0x01 != 0 {
        Mirroring::Vertical
    } else {
        Mirroring::Horizontal
    };

    let mapper_id = (flags7 & 0xF0) | (flags6 >> 4);

    Ok(InesHeader {
        prg_rom_banks: header[4],
        chr_rom_banks: header[5],
        mapper_id,
        mirroring,
        has_battery_backed_ram: flags6 & 0x02 != 0,
        has_trainer: flags6 & 0x04 != 0,
    })
}

pub fn read_ines_header<P: AsRef<Path>>(path: P) -> io::Result<[u8; INES_HEADER_SIZE]> {
    let mut file = File::open(path)?;
    let mut header = [0u8; INES_HEADER_SIZE];

    file.read_exact(&mut header)?;

    Ok(header)
}

pub fn parse_cartridge(bytes: &[u8]) -> Result<Cartridge, CartridgeParseError> {
    if bytes.len() < INES_HEADER_SIZE {
        return Err(CartridgeParseError::HeaderTooShort {
            actual: bytes.len(),
        });
    }

    let raw_header: [u8; INES_HEADER_SIZE] = bytes[..INES_HEADER_SIZE]
        .try_into()
        .expect("slice should be exactly 16 bytes long");

    let header = parse_ines_header(&raw_header)?;

    if header.prg_rom_banks == 0 {
        return Err(CartridgeParseError::MissingPrgRom);
    }

    let mapper = Mapper::new(header.mapper_id, header.prg_rom_banks, header.chr_rom_banks)?;

    let trainer_size = if header.has_trainer { TRAINER_SIZE } else { 0 };

    // this is the index of the first byte
    let trainer_start = INES_HEADER_SIZE;
    let prg_start = trainer_start + trainer_size;
    // prg_end is the same as the chr_start
    let prg_end = prg_start + header.prg_rom_size();
    let chr_end = prg_end + header.chr_rom_size();

    if bytes.len() < chr_end {
        return Err(CartridgeParseError::RomDataTooShort {
            expected_at_least: chr_end,
            actual: bytes.len(),
        });
    }

    let trainer = if header.has_trainer {
        Some(bytes[trainer_start..prg_start].to_vec())
    } else {
        None
    };

    let prg_rom = bytes[prg_start..prg_end].to_vec();

    let (chr_memory, chr_is_ram) = if header.chr_rom_size() == 0 {
        (vec![0; DEFAULT_CHR_RAM_SIZE], true)
    } else {
        (bytes[prg_end..chr_end].to_vec(), false)
    };

    Ok(Cartridge {
        header,
        mapper,
        trainer,
        prg_rom,
        chr_memory,
        chr_is_ram,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basic_ines_header() -> [u8; INES_HEADER_SIZE] {
        let mut header = [0u8; INES_HEADER_SIZE];

        header[0] = 0x4E;
        header[1] = 0x45;
        header[2] = 0x53;
        header[3] = 0x1A;

        // implicit return value
        header
    }

    fn build_test_rom(prg_banks: u8, chr_banks: u8, flags6: u8) -> Vec<u8> {
        let mut header = basic_ines_header();

        header[4] = prg_banks;
        header[5] = chr_banks;
        header[6] = flags6;

        let mut rom = header.to_vec();

        if flags6 & 0x04 != 0 {
            rom.extend(vec![0xCC; TRAINER_SIZE]);
        }

        rom.extend(vec![0xAA; prg_banks as usize * PRG_ROM_BANK_SIZE]);

        rom.extend(vec![0xBB; chr_banks as usize * CHR_ROM_BANK_SIZE]);

        rom
    }

    fn build_test_cartridge_with_mirroring(
        mirroring: Mirroring,
    ) -> Cartridge {
        let flags6 = match mirroring {
            Mirroring::Horizontal => 0x00,
            Mirroring::Vertical => 0x01,
            Mirroring::FourScreen => 0x08,
        };

        let rom = build_test_rom(1, 1, flags6);

        parse_cartridge(&rom)
            .expect("test cartridge should be valid")
    }

    #[test]
    fn parse_basic_ines_header() {
        let mut header = basic_ines_header();

        header[4] = 2;
        header[5] = 1;
        header[6] = 0x01;

        let parsed = parse_ines_header(&header).expect("header should be valid");

        assert_eq!(parsed.prg_rom_banks, 2);
        assert_eq!(parsed.chr_rom_banks, 1);

        assert_eq!(parsed.prg_rom_size(), 32 * 1024);
        assert_eq!(parsed.chr_rom_size(), 8 * 1024);

        assert_eq!(parsed.mapper_id, 0);
        assert_eq!(parsed.mirroring, Mirroring::Vertical);

        assert!(!parsed.has_battery_backed_ram);
        assert!(!parsed.has_trainer);
    }

    #[test]
    fn contatenate_mapper_id_from_flags() {
        let mut header = basic_ines_header();

        header[6] = 0x30;
        header[7] = 0x20;

        let parsed = parse_ines_header(&header).expect("header should be valid");

        assert_eq!(parsed.mapper_id, 0x23);
    }

    #[test]
    fn reject_nes2_format() {
        let mut header = basic_ines_header();

        header[7] = 0x08;

        let result = parse_ines_header(&header);

        assert_eq!(result, Err(HeaderParseError::Nes2FormatUnsupported));
    }

    #[test]
    fn read_battery_and_trainer_flags() {
        let mut header = basic_ines_header();

        header[6] = 0x06;

        let parsed = parse_ines_header(&header).expect("header should be valid");

        assert!(parsed.has_battery_backed_ram);
        assert!(parsed.has_trainer);
    }

    #[test]
    fn read_four_screen_mirroring() {
        let mut header = basic_ines_header();

        header[6] = 0x08;

        let parsed = parse_ines_header(&header).expect("header should be valid");

        assert_eq!(parsed.mirroring, Mirroring::FourScreen);
    }

    #[test]
    fn accept_valid_ines_header() {
        let mut header = [0u8; INES_HEADER_SIZE];

        header[0] = 0x4E;
        header[1] = 0x45;
        header[2] = 0x53;
        header[3] = 0x1A;

        assert!(has_valid_ines_header(&header));
    }

    #[test]
    fn reject_invalid_ines_header() {
        let header = [0u8; INES_HEADER_SIZE];

        assert!(!has_valid_ines_header(&header));
    }

    #[test]
    fn reject_data_that_is_too_short() {
        let data = [0x4E, 0x45, 0x53, 0x1A];

        assert!(!has_valid_ines_header(&data));
    }

    #[test]
    fn read_ines_header_from_file() {
        let path =
            std::env::temp_dir().join(format!("rust_nes_header_test_{}.nes", std::process::id()));

        let mut rom_data = [0u8; 32];

        rom_data[0] = 0x4E;
        rom_data[1] = 0x45;
        rom_data[2] = 0x53;
        rom_data[3] = 0x1A;
        rom_data[4] = 1;

        std::fs::write(&path, rom_data).expect("failed to write temporary ROM file");

        let header = read_ines_header(&path).expect("failed to read ROM header");

        std::fs::remove_file(&path).expect("failed to delete temporary ROM file");

        assert_eq!(&header[0..4], &[0x4E, 0x45, 0x53, 0x1A]);
        assert_eq!(header[4], 1);
    }

    #[test]
    fn split_prg_and_chr_rom() {
        let rom = build_test_rom(1, 1, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        assert_eq!(cartridge.prg_rom().len(), PRG_ROM_BANK_SIZE);

        assert_eq!(cartridge.chr_memory().len(), CHR_ROM_BANK_SIZE);

        assert_eq!(cartridge.prg_rom()[0], 0xAA);
        assert_eq!(cartridge.chr_memory()[0], 0xBB);

        assert!(cartridge.trainer().is_none());
        assert!(!cartridge.chr_is_ram());
    }

    #[test]
    fn split_trainer_prg() {
        let rom = build_test_rom(1, 1, 0x04);

        let cartridge = parse_cartridge(&rom).expect("ROM with trainer should be valid");

        let trainer = cartridge.trainer().expect("trainer should be available");

        assert_eq!(trainer.len(), TRAINER_SIZE);
        assert_eq!(trainer[0], 0xCC);

        assert_eq!(cartridge.prg_rom()[0], 0xAA);
        assert_eq!(cartridge.chr_memory()[0], 0xBB);
    }

    #[test]
    fn provide_default_chr_ram_if_no_chr_rom() {
        let rom = build_test_rom(1, 0, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM test should be valid");

        assert!(cartridge.chr_is_ram());

        assert_eq!(cartridge.chr_memory().len(), DEFAULT_CHR_RAM_SIZE);

        assert!(cartridge.chr_memory().iter().all(|byte| *byte == 0));
    }

    #[test]
    fn reject_rom_with_incomplete_data() {
        let mut header = basic_ines_header();

        header[4] = 1;
        header[5] = 1;

        let mut rom = header.to_vec();
        // We only add PRG-ROM data, but not enough to satisfy the CHR-ROM size
        rom.extend(vec![0xAA; PRG_ROM_BANK_SIZE]);

        let result = parse_cartridge(&rom);

        assert_eq!(
            result,
            Err(CartridgeParseError::RomDataTooShort {
                expected_at_least: INES_HEADER_SIZE + PRG_ROM_BANK_SIZE + CHR_ROM_BANK_SIZE,

                actual: INES_HEADER_SIZE + PRG_ROM_BANK_SIZE,
            })
        );
    }

    #[test]
    fn read_prg_16k_through_mapper000() {
        let mut rom = build_test_rom(1, 1, 0);

        let prg_start = INES_HEADER_SIZE;

        rom[prg_start] = 0x11;
        rom[prg_start + 0x3FFF] = 0x22;

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert_eq!(cartridge.cpu_read(0x8000), Some(0x11));

        assert_eq!(cartridge.cpu_read(0xBFFF), Some(0x22));

        assert_eq!(cartridge.cpu_read(0xC000), Some(0x11));

        assert_eq!(cartridge.cpu_read(0xFFFF), Some(0x22));
    }

    #[test]
    fn read_prg_32k_through_mapper000() {
        let mut rom = build_test_rom(2, 1, 0);

        let prg_start = INES_HEADER_SIZE;

        rom[prg_start] = 0x11;
        rom[prg_start + 0x3FFF] = 0x22;
        rom[prg_start + 0x4000] = 0x33;
        rom[prg_start + 0x7FFF] = 0x44;

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert_eq!(cartridge.cpu_read(0x8000), Some(0x11));
        assert_eq!(cartridge.cpu_read(0xBFFF), Some(0x22));
        assert_eq!(cartridge.cpu_read(0xC000), Some(0x33));
        assert_eq!(cartridge.cpu_read(0xFFFF), Some(0x44));
    }

    #[test]
    fn cpu_read_returns_none_for_unmapped_addresses() {
        let rom = build_test_rom(1, 1, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert_eq!(cartridge.cpu_read(0x0000), None);
        assert_eq!(cartridge.cpu_read(0x2000), None);
        assert_eq!(cartridge.cpu_read(0x6000), None);
        assert_eq!(cartridge.cpu_read(0x7FFF), None);
    }

    #[test]
    fn reject_unsupported_mapper() {
        let rom = build_test_rom(1, 1, 0x10); // mapper ID 1

        let result = parse_cartridge(&rom);

        assert_eq!(
            result,
            Err(CartridgeParseError::InvalidMapper(
                MapperError::UnsupportedMapper { mapper_id: 1 }
            ))
        );
    }

    #[test]
    fn read_chr_rom_through_mapper000() {
        let mut rom = build_test_rom(1, 1, 0);

        let chr_start = INES_HEADER_SIZE + PRG_ROM_BANK_SIZE;

        rom[chr_start] = 0x10;
        rom[chr_start + 0x0FFF] = 0x20;
        rom[chr_start + 0x1000] = 0x30;
        rom[chr_start + 0x1FFF] = 0x40;

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert_eq!(cartridge.ppu_read(0x0000), Some(0x10));

        assert_eq!(cartridge.ppu_read(0x0FFF), Some(0x20));

        assert_eq!(cartridge.ppu_read(0x1000), Some(0x30));

        assert_eq!(cartridge.ppu_read(0x1FFF), Some(0x40));
    }

    #[test]
    fn ppu_read_returns_none_for_nametable_addresses() {
        let rom = build_test_rom(1, 1, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert_eq!(cartridge.ppu_read(0x2000), None);

        assert_eq!(cartridge.ppu_read(0x2FFF), None);

        assert_eq!(cartridge.ppu_read(0x3000), None);

        assert_eq!(cartridge.ppu_read(0x3FFF), None);
    }

    #[test]
    fn reject_ppu_write_to_chr_rom() {
        let rom = build_test_rom(1, 1, 0);

        let mut cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        let before_write = cartridge.ppu_read(0x0000).expect("Should be mapped");

        let result = cartridge.ppu_write(0x0000, 0xFF);

        let after_write = cartridge.ppu_read(0x0000).expect("Should be mapped");

        assert_eq!(result, PpuWriteResult::ReadOnly);

        assert_eq!(before_write, after_write);
    }

    #[test]
    fn chr_ram_initially_zero() {
        let rom = build_test_rom(1, 0, 0);

        let cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert!(cartridge.chr_is_ram());

        assert!(cartridge.chr_memory().iter().all(|byte| *byte == 0));
    }

    #[test]
    fn ppu_write_to_chr_ram() {
        let rom = build_test_rom(1, 0, 0);

        let mut cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert!(cartridge.chr_is_ram());

        assert_eq!(cartridge.ppu_read(0x0000), Some(0x00));

        let result = cartridge.ppu_write(0x0000, 0xAA);

        assert_eq!(result, PpuWriteResult::Written);

        let value = cartridge.ppu_read(0x0000).expect("Should be mapped");

        assert_eq!(value, 0xAA);
    }

    #[test]
    fn ppu_write_unmapped_outside_chr_ram() {
        let rom = build_test_rom(1, 0, 0);

        let mut cartridge = parse_cartridge(&rom).expect("ROM Mapper 0 should be valid");

        assert!(cartridge.chr_is_ram());

        let before_write = cartridge.ppu_read(0x2000);

        let result = cartridge.ppu_write(0x2000, 0xAA);

        assert_eq!(result, PpuWriteResult::Unmapped);

        let after_write = cartridge.ppu_read(0x2000);

        assert_eq!(before_write, after_write);
    }

    #[test]
    fn reject_mapper000_with_more_than_1_chr_rom_banks() {
        let rom = build_test_rom(1, 2, 0);

        let result = parse_cartridge(&rom);

        assert_eq!(
            result,
            Err(CartridgeParseError::InvalidMapper(
                MapperError::InvalidMapper000(
                    crate::mapper::mapper000::Mapper000Error::UnsupportedChrBankCount { actual: 2 }
                )
            ))
        );
    }

    #[test]
    fn cartridge_returns_mirroring_mode() {
        let cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Vertical,
            );

        assert_eq!(
            cartridge.mirroring(),
            Mirroring::Vertical
        );
    }
}
