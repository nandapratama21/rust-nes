use std::fmt;

const CPU_PRG_ROM_START: u16 = 0x8000;
// Remember that the PPU address not accessed by the CPU itself. CPU only access the PPU through registers at 0x2000-0x2007, and the PPU will then access the CHR-ROM/RAM at 0x0000-0x1FFF
const PPU_CHR_START: u16 = 0x0000;
const PPU_CHR_END: u16 = 0x1FFF;

const PRG_ROM_BANK_SIZE: usize = 16 * 1024;
const CHR_ROM_BANK_SIZE: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapper000Error {
    UnsupportedPrgBankCount { actual: u8 },
    UnsupportedChrBankCount { actual: u8 },
}

impl fmt::Display for Mapper000Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPrgBankCount { actual } => {
                write!(
                    formatter,
                    "Mapper 0 only supports 1 or 2 PRG-ROM banks, \
                     but the header indicates {actual} banks"
                )
            }
            Self::UnsupportedChrBankCount { actual } => {
                write!(
                    formatter,
                    "Mapper 0 only supports 0 or 1 CHR-ROM banks, \
                     but the header indicates {actual} banks"
                )
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mapper000 {
    prg_rom_banks: u8,
    chr_rom_banks: u8,
}

impl Mapper000 {
    pub fn new(prg_rom_banks: u8, chr_rom_banks: u8) -> Result<Self, Mapper000Error> {
        if !matches!(prg_rom_banks, 1 | 2) {
            return Err(Mapper000Error::UnsupportedPrgBankCount {
                actual: prg_rom_banks,
            });
        }

        if chr_rom_banks > 1 {
            return Err(Mapper000Error::UnsupportedChrBankCount {
                actual: chr_rom_banks,
            });
        }

        Ok(Self {
            prg_rom_banks,
            chr_rom_banks,
        })
    }

    pub fn map_cpu_read(&self, address: u16) -> Option<usize> {
        if address < CPU_PRG_ROM_START {
            return None;
        }

        let relative_address = usize::from(address - CPU_PRG_ROM_START);

        if self.prg_rom_banks == 1 {
            Some(relative_address % PRG_ROM_BANK_SIZE)
        } else {
            Some(relative_address)
        }
    }

    fn map_ppu_address(address: u16) -> Option<usize> {
        if (PPU_CHR_START..=PPU_CHR_END).contains(&address) {
            Some(usize::from(address - PPU_CHR_START))
        } else {
            None
        }
    }

    pub fn map_ppu_read(&self, address: u16) -> Option<usize> {
        Self::map_ppu_address(address)
    }

    pub fn map_ppu_write(&self, address: u16) -> Option<usize> {
        Self::map_ppu_address(address)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn accept_1_or_2_prg_rom_banks() {
        assert!(Mapper000::new(1, 1).is_ok());
        assert!(Mapper000::new(2, 1).is_ok());
    }

    #[test]
    fn reject_unsupported_prg_rom_banks() {
        assert_eq!(
            Mapper000::new(0, 1),
            Err(Mapper000Error::UnsupportedPrgBankCount { actual: 0 })
        );
        assert_eq!(
            Mapper000::new(3, 1),
            Err(Mapper000Error::UnsupportedPrgBankCount { actual: 3 })
        );
        assert_eq!(
            Mapper000::new(4, 1),
            Err(Mapper000Error::UnsupportedPrgBankCount { actual: 4 })
        );
    }

    #[test]
    fn reject_unsupported_chr_rom_banks() {
        assert_eq!(
            Mapper000::new(1, 2),
            Err(Mapper000Error::UnsupportedChrBankCount { actual: 2 })
        );
    }

    #[test]
    fn accept_chr_ram_or_chr_rom_banks() {
        // chr_ram is indicated by 0 CHR-ROM banks
        assert!(Mapper000::new(1, 0).is_ok());

        // chr_rom 1 bank is indicated by 1 CHR-ROM bank
        assert!(Mapper000::new(1, 1).is_ok());
    }

    #[test]
    fn not_map_cpu_read_below_0x8000() {
        let mapper = Mapper000::new(1, 1).expect("One bank of PRG-ROM should be supported");

        assert_eq!(mapper.map_cpu_read(0x0000), None);

        // some family basic games have RAM at 0x6000-0x7FFF, but we don't support that yet
        assert_eq!(mapper.map_cpu_read(0x6000), None);
        assert_eq!(mapper.map_cpu_read(0x7FFF), None);
    }

    #[test]
    fn map_cpu_read_with_1_prg_rom_bank() {
        let mapper = Mapper000::new(1, 1).expect("One bank of PRG-ROM should be supported");

        assert_eq!(mapper.map_cpu_read(0x8000), Some(0x0000));
        assert_eq!(mapper.map_cpu_read(0xBFFF), Some(0x3FFF));
        assert_eq!(mapper.map_cpu_read(0xC000), Some(0x0000));
        assert_eq!(mapper.map_cpu_read(0xFFFF), Some(0x3FFF));
    }

    #[test]
    fn map_cpu_read_with_2_prg_rom_banks() {
        let mapper = Mapper000::new(2, 1).expect("Two banks of PRG-ROM should be supported");

        assert_eq!(mapper.map_cpu_read(0x8000), Some(0x0000));
        assert_eq!(mapper.map_cpu_read(0xBFFF), Some(0x3FFF));
        assert_eq!(mapper.map_cpu_read(0xC000), Some(0x4000));
        assert_eq!(mapper.map_cpu_read(0xFFFF), Some(0x7FFF));
    }

    #[test]
    fn map_cpu_read_with_1_prg_rom_bank_still_in_range() {
        let mapper = Mapper000::new(1, 1).expect("One bank of PRG-ROM should be supported");

        for address in 0x8000..=0xFFFF {
            let mapped_address = mapper.map_cpu_read(address).expect("Should be mapped");
            assert!(mapped_address < PRG_ROM_BANK_SIZE);
        }
    }

    #[test]
    fn map_cpu_read_with_2_prg_rom_banks_still_in_range() {
        let mapper = Mapper000::new(2, 1).expect("Two banks of PRG-ROM should be supported");

        for address in 0x8000..=0xFFFF {
            let mapped_address = mapper.map_cpu_read(address).expect("Should be mapped");
            assert!(mapped_address < PRG_ROM_BANK_SIZE * 2);
        }
    }

    #[test]
    fn map_ppu_read() {
        let mapper = Mapper000::new(1, 1).expect("Mapper 0 configuration should be valid");

        assert_eq!(mapper.map_ppu_read(0x0000), Some(0x0000));

        assert_eq!(mapper.map_ppu_read(0x0FFF), Some(0x0FFF));

        assert_eq!(mapper.map_ppu_read(0x1000), Some(0x1000));

        assert_eq!(mapper.map_ppu_read(0x1FFF), Some(0x1FFF));
    }

    #[test]
    fn map_ppu_write() {
        let mapper = Mapper000::new(1, 1).expect("Mapper 0 configuration should be valid");

        assert_eq!(mapper.map_ppu_write(0x0000), Some(0x0000));

        assert_eq!(mapper.map_ppu_write(0x0FFF), Some(0x0FFF));

        assert_eq!(mapper.map_ppu_write(0x1000), Some(0x1000));

        assert_eq!(mapper.map_ppu_write(0x1FFF), Some(0x1FFF));
    }

    #[test]
    fn not_map_ppu_out_of_range() {
        let mapper = Mapper000::new(1, 1).expect("Mapper 0 configuration should be valid");

        assert_eq!(mapper.map_ppu_read(0x2000), None);

        assert_eq!(mapper.map_ppu_write(0x2000), None);
    }
}
