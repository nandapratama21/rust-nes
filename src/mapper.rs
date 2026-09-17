pub mod mapper000;

use std::fmt;

use self::mapper000::{Mapper000, Mapper000Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapper {
    Mapper000(Mapper000),
}

impl Mapper {
    pub fn new(mapper_id: u8, prg_rom_banks: u8, chr_rom_banks: u8) -> Result<Self, MapperError> {
        match mapper_id {
            0 => {
                let mapper = Mapper000::new(prg_rom_banks, chr_rom_banks)
                    .map_err(MapperError::InvalidMapper000)?;

                Ok(Self::Mapper000(mapper))
            }

            // `0` above is a literal pattern and matches only mapper ID 0.
            // `actual` is a pattern binding: it matches any other value and
            // creates a local variable containing that unmatched mapper ID.
            // Unlike `actual`, `_` would also match any value but discard it.
            actual => Err(MapperError::UnsupportedMapper { mapper_id: actual }),
        }
    }

    pub fn map_cpu_read(&self, address: u16) -> Option<usize> {
        match self {
            Self::Mapper000(mapper) => mapper.map_cpu_read(address),
        }
    }

    pub fn map_ppu_read(&self, address: u16) -> Option<usize> {
        match self {
            Self::Mapper000(mapper) => mapper.map_ppu_read(address),
        }
    }

    pub fn map_ppu_write(&self, address: u16) -> Option<usize> {
        match self {
            Self::Mapper000(mapper) => mapper.map_ppu_write(address),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapperError {
    UnsupportedMapper { mapper_id: u8 },

    // That means the cartridge has a mapper ID of 0, but have errors in the mapper000 itself, such as unsupported PRG-ROM bank count
    InvalidMapper000(Mapper000Error),
}

impl fmt::Display for MapperError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedMapper { mapper_id } => {
                write!(
                    formatter,
                    "mapper {mapper_id} is not supported by this emulator",
                )
            }

            Self::InvalidMapper000(error) => {
                write!(formatter, "{error}")
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn create_mapper000_with_mapper_id_0() {
        let mapper = Mapper::new(0, 1, 1).expect("Mapper 0 should be supported");

        assert_eq!(mapper.map_cpu_read(0x8000), Some(0x0000));
        assert_eq!(mapper.map_cpu_read(0xC000), Some(0x0000));
    }

    #[test]
    fn reject_unsupported_mapper_id() {
        assert_eq!(
            Mapper::new(1, 1, 1),
            Err(MapperError::UnsupportedMapper { mapper_id: 1 })
        );
    }

    #[test]
    fn create_mapper000_with_invalid_prg_banks() {
        assert_eq!(
            Mapper::new(0, 3, 1),
            Err(MapperError::InvalidMapper000(
                Mapper000Error::UnsupportedPrgBankCount { actual: 3 }
            ))
        );
    }

    #[test]
    fn map_ppu_addresses_for_mapper000() {
        let mapper = Mapper::new(0, 1, 1).expect("Mapper 0 should be supported");

        assert_eq!(mapper.map_ppu_read(0x0000), Some(0x0000));

        assert_eq!(mapper.map_ppu_read(0x1FFF), Some(0x1FFF));

        assert_eq!(mapper.map_ppu_write(0x1234), Some(0x1234));

        assert_eq!(mapper.map_ppu_read(0x2000), None);
    }
}
