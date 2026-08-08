use crate::cartridge::Cartridge;

pub const CPU_RAM_SIZE: usize = 2 * 1024;

const CPU_RAM_MIRROR_END: u16 = 0x1FFF;
const CPU_RAM_MIRROR_MASK: u16 = 0x07FF;

const CARTRIDGE_PRG_START: u16 = 0x8000;

// Only convention, dont say unimplemented_read_value its true
const UNIMPLEMENTED_READ_VALUE: u8 = 0x00;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BusAccess {
    Read { address: u16, value: u8 },
    Write { address: u16, value: u8 },
}

#[derive(Debug)]
pub struct CpuBus {
    ram: [u8; CPU_RAM_SIZE],
    cartridge: Cartridge,

    #[cfg(test)]
    read_log: Vec<(u16, u8)>,

    #[cfg(test)]
    write_log: Vec<(u16, u8)>,

    #[cfg(test)]
    access_log: Vec<BusAccess>,
}

impl CpuBus {
    #[cfg(test)]
    pub(crate) fn clear_read_log(&mut self) {
        self.read_log.clear();
    }

    #[cfg(test)]
    pub(crate) fn read_log(&self) -> &[(u16, u8)] {
        &self.read_log
    }

    #[cfg(test)]
    pub(crate) fn clear_write_log(&mut self) {
        self.write_log.clear();
    }

    #[cfg(test)]
    pub(crate) fn write_log(&self) -> &[(u16, u8)] {
        &self.write_log
    }

    #[cfg(test)]
    pub(crate) fn clear_access_log(&mut self) {
        self.access_log.clear();
    }

    #[cfg(test)]
    pub(crate) fn access_log(&self) -> &[BusAccess] {
        &self.access_log
    }

    pub fn new(cartridge: Cartridge) -> Self {
        Self {
            ram: [0; CPU_RAM_SIZE],
            cartridge,

            #[cfg(test)]
            read_log: Vec::new(),

            #[cfg(test)]
            write_log: Vec::new(),

            #[cfg(test)]
            access_log: Vec::new(),
        }
    }

    fn ram_index(address: u16) -> usize {
        usize::from(address & CPU_RAM_MIRROR_MASK)
    }

    pub fn read(&mut self, address: u16) -> u8 {
        let value = match address {
            0x0000..=CPU_RAM_MIRROR_END => {
                let index = Self::ram_index(address);
                self.ram[index]
            }

            CARTRIDGE_PRG_START..=0xFFFF => self
                .cartridge
                .cpu_read(address)
                .unwrap_or(UNIMPLEMENTED_READ_VALUE),

            _ => UNIMPLEMENTED_READ_VALUE,
        };
        #[cfg(test)]
        {
            self.read_log.push((address, value));

            self.access_log.push(BusAccess::Read { address, value });
        }

        value
    }

    pub fn write(&mut self, address: u16, value: u8) {
        #[cfg(test)]
        {
            self.write_log.push((address, value));
            self.access_log.push(BusAccess::Write { address, value });
        }

        match address {
            0x0000..=CPU_RAM_MIRROR_END => {
                let index = Self::ram_index(address);
                self.ram[index] = value;
            }

            _ => {
                // Another unimplemented write, just ignore it
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cartridge::{
        CHR_ROM_BANK_SIZE, INES_HEADER_SIZE, PRG_ROM_BANK_SIZE, parse_cartridge,
    };

    fn build_nrom_rom(prg_banks: u8) -> Vec<u8> {
        let prg_size = usize::from(prg_banks) * PRG_ROM_BANK_SIZE;

        let rom_size = INES_HEADER_SIZE + prg_size + CHR_ROM_BANK_SIZE;

        let mut rom = vec![0; rom_size];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;

        rom[4] = prg_banks;
        rom[5] = 1;

        rom
    }

    fn build_test_bus(rom: &[u8]) -> CpuBus {
        let cartridge = parse_cartridge(rom).expect("ROM test should be valid");

        CpuBus::new(cartridge)
    }

    #[test]
    fn ram_internal_starts_with_zeros() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        assert_eq!(bus.read(0x0000), 0);
        assert_eq!(bus.read(0x0001), 0);
        assert_eq!(bus.read(0x07FF), 0);
    }

    #[test]
    fn can_write_and_read_internal_ram() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x0000, 0x12);
        bus.write(0x0123, 0x34);
        bus.write(0x07FF, 0x56);

        assert_eq!(bus.read(0x0000), 0x12);
        assert_eq!(bus.read(0x0123), 0x34);
        assert_eq!(bus.read(0x07FF), 0x56);
    }

    #[test]
    fn read_write_internal_ram_through_all_mirrors() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x0002, 0xAB);

        assert_eq!(bus.read(0x0002), 0xAB);
        assert_eq!(bus.read(0x0802), 0xAB);
        assert_eq!(bus.read(0x1002), 0xAB);
        assert_eq!(bus.read(0x1802), 0xAB);
    }

    #[test]
    fn write_mirror_affects_internal_ram() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x1802, 0xCD);

        assert_eq!(bus.read(0x0002), 0xCD);
        assert_eq!(bus.read(0x0802), 0xCD);
        assert_eq!(bus.read(0x1002), 0xCD);
        assert_eq!(bus.read(0x1802), 0xCD);
    }

    #[test]
    fn ram_mirror_boundaries_map_to_same_internal_location() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x07FF, 0xEF);

        for address in [0x07FF, 0x0FFF, 0x17FF, 0x1FFF] {
            assert_eq!(
                bus.read(address),
                0xEF,
                "address {address:04X} wrong mapped value",
            );
        }
    }

    #[test]
    fn read_cartridge_prg_16k_through_bus() {
        let mut rom = build_nrom_rom(1);

        let prg_start = INES_HEADER_SIZE;

        rom[prg_start] = 0x11;
        rom[prg_start + 0x3FFF] = 0x22;

        let mut bus = build_test_bus(&rom);

        assert_eq!(bus.read(0x8000), 0x11);
        assert_eq!(bus.read(0xBFFF), 0x22);

        assert_eq!(bus.read(0xC000), 0x11);
        assert_eq!(bus.read(0xFFFF), 0x22);
    }

    #[test]
    fn read_cartridge_prg_32k_through_bus() {
        let mut rom = build_nrom_rom(2);

        let prg_start = INES_HEADER_SIZE;

        rom[prg_start] = 0x11;
        rom[prg_start + 0x3FFF] = 0x22;
        rom[prg_start + 0x4000] = 0x33;
        rom[prg_start + 0x7FFF] = 0x44;

        let mut bus = build_test_bus(&rom);

        assert_eq!(bus.read(0x8000), 0x11);
        assert_eq!(bus.read(0xBFFF), 0x22);
        assert_eq!(bus.read(0xC000), 0x33);
        assert_eq!(bus.read(0xFFFF), 0x44);
    }

    #[test]
    fn ram_and_cartridge_have_different_address_spaces() {
        let mut rom = build_nrom_rom(1);

        rom[INES_HEADER_SIZE] = 0x44;

        let mut bus = build_test_bus(&rom);

        bus.write(0x0000, 0x99);

        assert_eq!(bus.read(0x0000), 0x99);
        assert_eq!(bus.read(0x0800), 0x99);

        assert_eq!(bus.read(0x8000), 0x44);
        assert_eq!(bus.read(0xC000), 0x44);
    }

    #[test]
    fn address_spaces_not_implemented_should_return_zero() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        assert_eq!(bus.read(0x2000), 0);
        assert_eq!(bus.read(0x3FFF), 0);
        assert_eq!(bus.read(0x4000), 0);
        assert_eq!(bus.read(0x4014), 0);
        assert_eq!(bus.read(0x4016), 0);
        assert_eq!(bus.read(0x6000), 0);
        assert_eq!(bus.read(0x7FFF), 0);
    }

    #[test]
    fn write_to_unimplemented_address_space_has_no_effect() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x2000, 0xFF);
        assert_eq!(bus.read(0x2000), 0);
    }

    #[test]
    fn write_to_cartridge_address_space_has_no_effect() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x8000, 0xFF);
        assert_eq!(bus.read(0x8000), 0x00);
    }

    #[test]
    fn read_log_records_address_and_returned_value() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x0002, 0xAB);
        bus.clear_read_log();
        bus.clear_write_log();

        assert_eq!(bus.read(0x0002), 0xAB);
        assert_eq!(bus.read(0x2000), UNIMPLEMENTED_READ_VALUE);

        assert_eq!(
            bus.read_log(),
            &[(0x0002, 0xAB), (0x2000, UNIMPLEMENTED_READ_VALUE),]
        );
    }

    #[test]
    fn write_log_records_internal_and_unimplemented_writes() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.clear_write_log();

        bus.write(0x0002, 0xAB);
        bus.write(0x2000, 0xCD);

        assert_eq!(bus.write_log(), &[(0x0002, 0xAB), (0x2000, 0xCD),]);

        bus.clear_write_log();
        assert!(bus.write_log().is_empty());
    }

    #[test]
    fn access_log_records_reads_and_writes_in_order() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x0002, 0xAB);
        bus.clear_access_log();

        assert_eq!(bus.read(0x0002), 0xAB);
        bus.write(0x0003, 0xCD);
        assert_eq!(bus.read(0x2000), UNIMPLEMENTED_READ_VALUE);

        assert_eq!(
            bus.access_log(),
            &[
                BusAccess::Read {
                    address: 0x0002,
                    value: 0xAB,
                },
                BusAccess::Write {
                    address: 0x0003,
                    value: 0xCD,
                },
                BusAccess::Read {
                    address: 0x2000,
                    value: UNIMPLEMENTED_READ_VALUE,
                },
            ]
        );

        bus.clear_access_log();
        assert!(bus.access_log().is_empty());
    }
}
