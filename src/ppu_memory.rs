use crate::cartridge::{
    Cartridge,
    Mirroring,
    PpuWriteResult,
};

pub const PPU_ADDRESS_MASK: u16 =
    0x3FFF;

pub const PATTERN_TABLE_START: u16 =
    0x0000;

pub const PATTERN_TABLE_END: u16 =
    0x1FFF;

pub const NAMETABLE_START: u16 =
    0x2000;

pub const NAMETABLE_END: u16 =
    0x2FFF;

pub const NAMETABLE_MIRROR_START: u16 =
    0x3000;

pub const NAMETABLE_MIRROR_END: u16 =
    0x3EFF;

pub const PALETTE_START: u16 =
    0x3F00;

pub const PALETTE_END: u16 =
    0x3FFF;

pub const NAMETABLE_SIZE: usize =
    0x0400;

pub const FOUR_SCREEN_NAMETABLE_RAM_SIZE: usize =
    4 * NAMETABLE_SIZE;

pub const PALETTE_RAM_SIZE: usize =
    0x20;

const PALETTE_INDEX_MASK: u16 =
    // Palette RAM has 32 slots, indexed from 0 through 31.
    0x001F;

const PALETTE_VALUE_MASK: u8 =
    // Each slot stores a 6-bit color index: 0x00 through 0x3F,
    // which represents 64 possible color values.
    0x3F;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
)]
pub struct PpuMemory {
    nametable_ram:
        [u8; FOUR_SCREEN_NAMETABLE_RAM_SIZE],

    palette_ram:
        [u8; PALETTE_RAM_SIZE],
}

impl Default for PpuMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl PpuMemory {
    pub fn new() -> Self {
        Self {
            nametable_ram:
                [0; FOUR_SCREEN_NAMETABLE_RAM_SIZE],

            palette_ram:
                [0; PALETTE_RAM_SIZE],
        }
    }

    pub fn read(
        &mut self,
        cartridge: &mut Cartridge,
        address: u16,
    ) -> u8 {
        let address =
            Self::normalize_address(
                address,
            );

        match address {
            PATTERN_TABLE_START
                ..=PATTERN_TABLE_END =>
            {
                cartridge
                    .ppu_read(address)
                    .unwrap_or(0)
            }

            NAMETABLE_START
                ..=NAMETABLE_END
            | NAMETABLE_MIRROR_START
                ..=NAMETABLE_MIRROR_END =>
            {
                let index =
                    Self::nametable_ram_index(
                        address,
                        cartridge.mirroring(),
                    );

                self.nametable_ram[index]
            }

            PALETTE_START
                ..=PALETTE_END =>
            {
                let index =
                    Self::palette_index(
                        address,
                    );

                self.palette_ram[index]
            }

            _ => unreachable!(
                "PPU address should have been normalized to 14 bits"
            ),
        }
    }

    pub fn write(
        &mut self,
        cartridge: &mut Cartridge,
        address: u16,
        value: u8,
    ) {
        let address =
            Self::normalize_address(
                address,
            );

        match address {
            PATTERN_TABLE_START
                ..=PATTERN_TABLE_END =>
            {
                let _ =
                    cartridge.ppu_write(
                        address,
                        value,
                    );
            }

            NAMETABLE_START
                ..=NAMETABLE_END
            | NAMETABLE_MIRROR_START
                ..=NAMETABLE_MIRROR_END =>
            {
                let index =
                    Self::nametable_ram_index(
                        address,
                        cartridge.mirroring(),
                    );

                self.nametable_ram[index] =
                    value;
            }

            PALETTE_START
                ..=PALETTE_END =>
            {
                let index =
                    Self::palette_index(
                        address,
                    );

                self.palette_ram[index] =
                    value
                        & PALETTE_VALUE_MASK;
            }

            _ => unreachable!(
                "PPU address should have been normalized to 14 bits"
            ),
        }
    }

    fn normalize_nametable_address(
        address: u16,
    ) -> u16 {
        match address {
            0x3000..=0x3EFF => {
                address - 0x1000
            }

            _ => {
                address
            }
        }
    }

    fn logical_nametable_and_offset(
        address: u16,
    ) -> (usize, usize) {
        let offset =
            usize::from(
                address - NAMETABLE_START,
            );

        let logical_table =
            offset / NAMETABLE_SIZE;

        let in_table_offset =
            offset % NAMETABLE_SIZE;

        (
            logical_table,
            in_table_offset,
        )
    }

    fn normalize_address(
        address: u16,
    ) -> u16 {
        address
            & PPU_ADDRESS_MASK
    }

    fn physical_nametable(
        logical_table: usize,
        mirroring: Mirroring,
    ) -> usize {
        match mirroring {
            Mirroring::Vertical => {
                match logical_table {
                    0 | 2 => 0,
                    1 | 3 => 1,
                    _ => unreachable!(),
                }
            }

            Mirroring::Horizontal => {
                match logical_table {
                    0 | 1 => 0,
                    2 | 3 => 1,
                    _ => unreachable!(),
                }
            }

            Mirroring::FourScreen => {
                logical_table
            }
        }
    }

    fn nametable_ram_index(
        address: u16,
        mirroring: Mirroring,
    ) -> usize {
        let normalized =
            Self::normalize_nametable_address(
                address,
            );

        let (
            logical_table,
            in_table_offset,
        ) =
            Self::logical_nametable_and_offset(
                normalized,
            );

        let physical_table =
            Self::physical_nametable(
                logical_table,
                mirroring,
            );

        physical_table
            * NAMETABLE_SIZE
            + in_table_offset
    }

    fn palette_index(
        address: u16,
    ) -> usize {
        let mut index =
            (address - PALETTE_START)
                & PALETTE_INDEX_MASK;

        match index {
            0x10
            | 0x14
            | 0x18
            | 0x1C => {
                // These four sprite-palette entry-0 addresses mirror the
                // corresponding background-palette entry-0 addresses:
                // $3F10->$3F00, $3F14->$3F04, $3F18->$3F08, and
                // $3F1C->$3F0C. They share storage with the universal
                // background color, but sprite pixel index 0 is transparent,
                // not a fourth visible sprite color.
                index -= 0x10;
            }

            _ => {}
        }

        usize::from(index)
    }

    
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cartridge::{
        parse_cartridge,
        CHR_ROM_BANK_SIZE,
        INES_HEADER_SIZE,
        PRG_ROM_BANK_SIZE,
    };

    fn build_test_cartridge_with_chr_rom(
        first_chr_byte: u8,
    ) -> Cartridge {
        let chr_start =
            INES_HEADER_SIZE
            + PRG_ROM_BANK_SIZE;

        let mut rom =
            vec![
                0;
                INES_HEADER_SIZE
                    + PRG_ROM_BANK_SIZE
                    + CHR_ROM_BANK_SIZE
            ];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;

        rom[4] = 1;
        rom[5] = 1;
        rom[chr_start] = first_chr_byte;

        parse_cartridge(&rom)
            .expect("test CHR-ROM cartridge should be valid")
    }

    fn build_test_cartridge_with_mirroring(
        mirroring: Mirroring,
    ) -> Cartridge {
        let flags6 = match mirroring {
            Mirroring::Horizontal => 0x00,
            Mirroring::Vertical => 0x01,
            Mirroring::FourScreen => 0x08,
        };

        let mut rom =
            vec![
                0;
                INES_HEADER_SIZE
                    + PRG_ROM_BANK_SIZE
                    + CHR_ROM_BANK_SIZE
            ];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;
        rom[4] = 1;
        rom[5] = 1;
        rom[6] = flags6;

        parse_cartridge(&rom)
            .expect("test mirroring cartridge should be valid")
    }

    #[test]
    fn ppu_address_using_14_low_bits() {
        assert_eq!(
            PpuMemory::normalize_address(
                0x0000,
            ),
            0x0000
        );

        assert_eq!(
            PpuMemory::normalize_address(
                0x3FFF,
            ),
            0x3FFF
        );

        assert_eq!(
            PpuMemory::normalize_address(
                0x4000,
            ),
            0x0000
        );

        assert_eq!(
            PpuMemory::normalize_address(
                0x7FFF,
            ),
            0x3FFF
        );
    }

    #[test]
    fn default_creates_zeroed_ppu_memory() {
        let mut memory =
            PpuMemory::default();

        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Vertical,
            );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x2000,
            ),
            0
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x3F00,
            ),
            0
        );
    }

    #[test]
    fn read_pattern_table_byte_from_chr_rom() {
        let mut cartridge =
            build_test_cartridge_with_chr_rom(
                0x5A,
            );

        let mut memory =
            PpuMemory::new();

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x0000,
            ),
            0x5A
        );
    }

    #[test]
    fn write_to_chr_rom_does_not_change_pattern_table_byte() {
        let mut cartridge =
            build_test_cartridge_with_chr_rom(
                0x5A,
            );

        let mut memory =
            PpuMemory::new();

        memory.write(
            &mut cartridge,
            0x0000,
            0xA5,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x0000,
            ),
            0x5A
        );
    }

    #[test]
    fn vertical_mirroring_shares_nametable_data_between_2000_and_2800() {
        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Vertical,
            );

        let mut memory =
            PpuMemory::new();

        memory.write(
            &mut cartridge,
            0x2000,
            0x42,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x2800,
            ),
            0x42
        );
    }

    #[test]
    fn horizontal_mirroring_shares_nametable_data_between_2000_and_2400() {
        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Horizontal,
            );

        let mut memory =
            PpuMemory::new();

        memory.write(
            &mut cartridge,
            0x2000,
            0x42,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x2400,
            ),
            0x42
        );
    }

    #[test]
    fn four_screen_mirroring_keeps_all_nametables_independent() {
        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::FourScreen,
            );

        let mut memory =
            PpuMemory::new();

        for (address, value) in [
            (0x2000, 0x11),
            (0x2400, 0x22),
            (0x2800, 0x33),
            (0x2C00, 0x44),
        ] {
            memory.write(
                &mut cartridge,
                address,
                value,
            );
        }

        for (address, expected) in [
            (0x2000, 0x11),
            (0x2400, 0x22),
            (0x2800, 0x33),
            (0x2C00, 0x44),
        ] {
            assert_eq!(
                memory.read(
                    &mut cartridge,
                    address,
                ),
                expected
            );
        }
    }

    #[test]
    fn nametable_mirror_range_uses_the_same_memory_as_2000_range() {
        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Vertical,
            );

        let mut memory =
            PpuMemory::new();

        memory.write(
            &mut cartridge,
            0x3000,
            0x5A,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x2000,
            ),
            0x5A
        );

        memory.write(
            &mut cartridge,
            0x2EFF,
            0xA5,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x3EFF,
            ),
            0xA5
        );
    }

    #[test]
    fn palette_ram_reads_writes_and_mirrors_universal_entries() {
        let mut cartridge =
            build_test_cartridge_with_mirroring(
                Mirroring::Vertical,
            );

        let mut memory =
            PpuMemory::new();

        memory.write(
            &mut cartridge,
            0x3F00,
            0xFF,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x3F00,
            ),
            0x3F
        );

        memory.write(
            &mut cartridge,
            0x3F10,
            0x12,
        );

        assert_eq!(
            memory.read(
                &mut cartridge,
                0x3F00,
            ),
            0x12
        );

        for (mirror, base) in [
            (0x3F14, 0x3F04),
            (0x3F18, 0x3F08),
            (0x3F1C, 0x3F0C),
        ] {
            memory.write(
                &mut cartridge,
                mirror,
                0x2A,
            );

            assert_eq!(
                memory.read(
                    &mut cartridge,
                    base,
                ),
                0x2A
            );
        }
    }

    #[test]
    fn ppu_3000_3eff_mirror_to_2000_2eff() {
        assert_eq!(
            PpuMemory::normalize_nametable_address(
                0x3000,
            ),
            0x2000
        );

        assert_eq!(
            PpuMemory::normalize_nametable_address(
                0x33C0,
            ),
            0x23C0
        );

        assert_eq!(
            PpuMemory::normalize_nametable_address(
                0x3EFF,
            ),
            0x2EFF
        );
    }

    #[test]
    fn logical_nametable_compute_from_address() {
        assert_eq!(
            PpuMemory::logical_nametable_and_offset(
                0x2000,
            ),
            (0, 0x000)
        );

        assert_eq!(
            PpuMemory::logical_nametable_and_offset(
                0x23FF,
            ),
            (0, 0x3FF)
        );

        assert_eq!(
            PpuMemory::logical_nametable_and_offset(
                0x2400,
            ),
            (1, 0)
        );

        assert_eq!(
            PpuMemory::logical_nametable_and_offset(
                0x2800,
            ),
            (2, 0)
        );

        assert_eq!(
            PpuMemory::logical_nametable_and_offset(
                0x2C00,
            ),
            (3, 0)
        );
    }

    #[test]
    fn vertical_mirroring_maps_logical_tables_0_and_2_to_physical_0() {
        assert_eq!(
            PpuMemory::physical_nametable(
                0,
                Mirroring::Vertical,
            ),
            0
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                1,
                Mirroring::Vertical,
            ),
            1
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                2,
                Mirroring::Vertical,
            ),
            0
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                3,
                Mirroring::Vertical,
            ),
            1
        );
    }

    #[test]
    fn horizontal_mirroring_maps_logical_tables_0_and_1_to_physical_0() {
        assert_eq!(
            PpuMemory::physical_nametable(
                0,
                Mirroring::Horizontal,
            ),
            0
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                1,
                Mirroring::Horizontal,
            ),
            0
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                2,
                Mirroring::Horizontal,
            ),
            1
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                3,
                Mirroring::Horizontal,
            ),
            1
        );
    }

    #[test]
    fn four_screen_mirroring_keeps_all_logical_tables_distinct() {
        assert_eq!(
            PpuMemory::physical_nametable(
                0,
                Mirroring::FourScreen,
            ),
            0
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                1,
                Mirroring::FourScreen,
            ),
            1
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                2,
                Mirroring::FourScreen,
            ),
            2
        );

        assert_eq!(
            PpuMemory::physical_nametable(
                3,
                Mirroring::FourScreen,
            ),
            3
        );
    }


}
