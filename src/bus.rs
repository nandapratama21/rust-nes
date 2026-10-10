use crate::framebuffer::Framebuffer;
use crate::cartridge::Cartridge;
use crate::ppu::{Ppu, PpuEvents};
use crate::ppu_memory::PpuMemory;
use crate::controller::{
    ControllerState,
    StandardController,
};

pub const CPU_RAM_SIZE: usize = 2 * 1024;

const CPU_RAM_MIRROR_END: u16 = 0x1FFF;
const CPU_RAM_MIRROR_MASK: u16 = 0x07FF;

const CARTRIDGE_PRG_START: u16 = 0x8000;

// Only convention, dont say unimplemented_read_value its true
const UNIMPLEMENTED_READ_VALUE: u8 = 0x00;

const PPU_REGISTER_START: u16 = 0x2000;
const PPU_REGISTER_END: u16 = 0x3FFF;

const PPU_REGISTER_MASK: u16 = 0x0007;

// PPUCTRL is write-only, PPUSTATUS is read-only
const PPUCTRL: u16 = 0x2000;
const PPUMASK: u16 = 0x2001;
const PPUSTATUS: u16 = 0x2002;
const OAMADDR: u16 = 0x2003;
const OAMDATA: u16 = 0x2004;
const PPUSCROLL: u16 = 0x2005;
const PPUADDR: u16 = 0x2006;

const OAMDMA: u16 =
    0x4014;

// $2007 -> PPUDATA.
// This register is what makes the PPU's internal `v` register act as a
// PPU-memory address.
//
// A PPUDATA write should:
//   1. write to PPU memory at `v`;
//   2. increment `v` according to the PPUCTRL increment mode.
//
// A normal PPUDATA read should:
//   1. return the old internal read buffer;
//   2. load PPU memory at `v` into the read buffer;
//   3. increment `v`.
//
// Palette addresses ($3F00-$3FFF) are the exception: palette data is returned
// immediately instead of being delayed by the read buffer. The same read
// still refreshes the internal buffer from the nametable memory underneath
// the palette region. Only a PPUDATA read changes the read buffer; a PPUDATA
// write does not.
const PPUDATA: u16 = 0x2007;

const CONTROLLER_PORT_1: u16 =
    0x4016;

// A read from $4017 returns controller 2's serial data.
// A write to $4017 is reserved for the APU frame-counter register.
const CONTROLLER_PORT_2: u16 =
    0x4017;

// The remaining bits come from the expansion lines and open bus behavior.
// NESdev notes that standard NES controller reads commonly appear as $40 or
// $41, and games such as Paperboy rely on this behavior.
const CONTROLLER_READ_BASE: u8 =
    0x40;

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

    ppu: Ppu,
    ppu_memory: PpuMemory,

    ppu_nmi_edge_pending: bool,

    oam_dma_page_pending: Option<u8>,

    frame_ready_pending: bool,

    controller_1: StandardController,

    controller_2: StandardController,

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

            ppu: Ppu::new(),
            ppu_memory: PpuMemory::new(),
            ppu_nmi_edge_pending: false,
            oam_dma_page_pending: None,
            frame_ready_pending: false,
            controller_1: StandardController::default(),
            controller_2: StandardController::default(),
            #[cfg(test)]
            read_log: Vec::new(),

            #[cfg(test)]
            write_log: Vec::new(),

            #[cfg(test)]
            access_log: Vec::new(),
        }
    }

    pub fn ppu(&self) -> &Ppu {
        &self.ppu
    }

    pub fn framebuffer(
        &self,
    ) -> &Framebuffer {
        self.ppu.framebuffer()
    }

    pub fn set_controller_1_state(
        &mut self,
        state: ControllerState,
    ) {
        self.controller_1
            .set_state(
                state,
            );
    }

    pub fn set_controller_2_state(
        &mut self,
        state: ControllerState,
    ) {
        self.controller_2
            .set_state(
                state,
            );
    }

    fn latch_ppu_events(&mut self, events: PpuEvents) {
        if events.nmi_edge() {
            self.ppu_nmi_edge_pending = true;
        }

        if events.frame_ready() {
            self.frame_ready_pending =
                true;
        }
    }

    pub fn tick_ppu(&mut self) -> PpuEvents {
        let events = {
            let ppu =
                &mut self.ppu;

            let ppu_memory =
                &mut self.ppu_memory;

            let cartridge =
                &mut self.cartridge;

            ppu.tick_with_memory(
                |address| {
                    ppu_memory.read(
                        cartridge,
                        address,
                    )
                },
            )
        };

        self.latch_ppu_events(events);

        events
    }

    pub fn take_ppu_nmi_edge_pending(&mut self) -> bool {
        let pending = self.ppu_nmi_edge_pending;

        self.ppu_nmi_edge_pending = false;

        pending
    }

    pub fn take_frame_ready(
        &mut self,
    ) -> bool {
        std::mem::take(
            &mut self.frame_ready_pending,
        )
    }

    fn ram_index(address: u16) -> usize {
        // The internal RAM has 0x0800 bytes, which is 2^11. Therefore,
        // 0x07FF has its lowest 11 bits set to 1 and all higher bits set
        // to 0. ANDing with this mask keeps the lowest 11 address bits,
        // while clearing bits 11 and above. The result is equivalent to
        // address % 0x0800 because the modulus is a power of two.
        usize::from(address & CPU_RAM_MIRROR_MASK)
    }

    fn mirrored_ppu_register(address: u16) -> u16 {
        // The PPU register block from $2000 to $3FFF mirrors the eight
        // registers at $2000-$2007 repeatedly. PPU_REGISTER_MASK is 0x0007,
        // so this keeps the lowest 3 address bits and clears the higher bits.
        // Because the mirror period is 8 = 2^3, this is equivalent to
        // (address - PPU_REGISTER_START) % 8, followed by adding $2000.
        PPU_REGISTER_START | (address & PPU_REGISTER_MASK)
    }

    fn request_oam_dma(
        &mut self,
        page: u8,
    ) {
        self.oam_dma_page_pending =
            Some(page);
    }

    pub fn take_oam_dma_request(
        &mut self,
    ) -> Option<u8> {
        self.oam_dma_page_pending
            .take()
    }

    fn oam_dma_source_address(
        page: u8,
        offset: u8,
    ) -> u16 {
        (u16::from(page) << 8)
            | u16::from(offset)
    }

    pub fn oam_dma_read(
        &mut self,
        address: u16,
    ) -> u8 {
        self.read(address)
    }

    pub fn oam_dma_write(
        &mut self,
        value: u8,
    ) {
        self.ppu.write_oam_data(
            value,
        );
    }

    pub fn read(&mut self, address: u16) -> u8 {
        let value = match address {
            0x0000..=CPU_RAM_MIRROR_END => {
                let index = Self::ram_index(address);
                self.ram[index]
            }

            PPU_REGISTER_START..=PPU_REGISTER_END => self.read_ppu_register(address),

            CARTRIDGE_PRG_START..=0xFFFF => self
                .cartridge
                .cpu_read(address)
                .unwrap_or(UNIMPLEMENTED_READ_VALUE),

            CONTROLLER_PORT_1 => {
                CONTROLLER_READ_BASE
                    | self.controller_1.read()
            },

            CONTROLLER_PORT_2 => {
                CONTROLLER_READ_BASE
                    | self.controller_2.read()
            },

            _ => UNIMPLEMENTED_READ_VALUE,
        };
        #[cfg(test)]
        {
            self.read_log.push((address, value));

            self.access_log.push(BusAccess::Read { address, value });
        }

        value
    }

    fn read_ppu_register(&mut self, address: u16) -> u8 {
        let register = Self::mirrored_ppu_register(address);

        match register {
            PPUSTATUS => self.ppu.read_status(),

            OAMDATA => {
                self.ppu.read_oam_data()
            },

            PPUDATA => {
                self.read_ppudata()
            }

            _ => UNIMPLEMENTED_READ_VALUE,
        }
    }

    fn read_ppudata(
        &mut self,
    ) -> u8 {
        let address =
            self.ppu.ppudata_address();

        let value =
            if (0x3F00..=0x3FFF)
                .contains(&address)
            {
                // Palette reads bypass the delayed
                // return value.
                let palette_value =
                    self.ppu_memory_read(
                        address,
                    );

                // But the internal read buffer is
                // still refreshed from the mirrored
                // nametable "under" palette space.
                let shadow_address =
                    address - 0x1000;

                let shadow_value =
                    self.ppu_memory_read(
                        shadow_address,
                    );

                self.ppu
                    .set_data_read_buffer(
                        shadow_value,
                    );

                palette_value
            } else {
                let fetched =
                    self.ppu_memory_read(
                        address,
                    );

                self.ppu
                    .replace_data_read_buffer(
                        fetched,
                    )
            };

        self.ppu
            .increment_v_after_ppudata();

        value
    }

    fn write_ppudata(
        &mut self,
        value: u8,
    ) {
        let address =
            self.ppu.ppudata_address();

        self.ppu_memory_write(
            address,
            value,
        );

        self.ppu
            .increment_v_after_ppudata();
    }

    pub fn ppu_memory_read(
        &mut self,
        address: u16,
    ) -> u8 {
        self.ppu_memory.read(
            &mut self.cartridge,
            address,
        )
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

            PPU_REGISTER_START..=PPU_REGISTER_END => {
                self.write_ppu_register(address, value);
            }

            OAMDMA => {
                self.request_oam_dma(
                    value,
                );
            }

            // The game writes to $4016 to strobe both controllers at once.
            // It then reads their serial data through separate ports:
            // $4016 -> player 1, $4017 -> player 2.
            // This matches the NES controller polling protocol documented by
            // NESdev: one shared strobe write, followed by separate reads.
            CONTROLLER_PORT_1 => {
                let strobe =
                    value & 0x01 != 0;

                self.controller_1
                    .write_strobe(
                        strobe,
                    );

                self.controller_2
                    .write_strobe(
                        strobe,
                    );
            }

            _ => {
                // Another unimplemented write, just ignore it
            }
        }
    }

    pub fn ppu_memory_write(
        &mut self,
        address: u16,
        value: u8,
    ) {
        self.ppu_memory.write(
            &mut self.cartridge,
            address,
            value,
        );
    }

    fn write_ppu_register(&mut self, address: u16, value: u8) {
        let register = Self::mirrored_ppu_register(address);

        match register {
            PPUCTRL => {
                let events = self.ppu.write_ctrl(value);

                self.latch_ppu_events(events);
            }

            PPUMASK => {
                self.ppu.write_mask(value);
            }

            OAMADDR => {
                self.ppu.write_oam_addr(
                    value,
                );
            }

            OAMDATA => {
                self.ppu.write_oam_data(
                    value,
                );
            }

            PPUSCROLL => {
                self.ppu.write_scroll(
                    value,
                );
            }

            PPUADDR => {
                self.ppu.write_addr(
                    value,
                );
            }

            PPUDATA => {
                self.write_ppudata(
                    value,
                );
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

    use crate::controller::NesButton;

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

    fn build_test_bus_with_chr_ram() -> CpuBus {
        let rom_size =
            INES_HEADER_SIZE
            + PRG_ROM_BANK_SIZE;

        let mut rom =
            vec![0; rom_size];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;

        // One PRG-ROM bank and zero CHR-ROM banks
        // tell the cartridge parser to create CHR-RAM.
        rom[4] = 1;
        rom[5] = 0;

        build_test_bus(&rom)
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
        assert_eq!(bus.read(0x4016), 0x40);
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
    fn oam_dma_request_is_consumed_by_take() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(
            OAMDMA,
            0x02,
        );

        assert_eq!(
            bus.take_oam_dma_request(),
            Some(0x02),
        );

        assert_eq!(
            bus.take_oam_dma_request(),
            None,
        );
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

    #[test]
    fn ppu_register_addresses_repeat_every_eight_bytes() {
        assert_eq!(CpuBus::mirrored_ppu_register(0x2000), 0x2000);
        assert_eq!(CpuBus::mirrored_ppu_register(0x2007), 0x2007);
        assert_eq!(CpuBus::mirrored_ppu_register(0x2008), 0x2000);
        assert_eq!(CpuBus::mirrored_ppu_register(0x2012), 0x2002);
        assert_eq!(CpuBus::mirrored_ppu_register(0x3FF8), 0x2000);
        assert_eq!(CpuBus::mirrored_ppu_register(0x3FFF), 0x2007);
    }

    #[test]
    fn mirrored_ppu_status_read_clears_vblank_flag() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        let ticks_to_vblank_event = u64::from(crate::ppu::NTSC_DOTS_PER_SCANLINE)
            * u64::from(crate::ppu::NTSC_VBLANK_START_SCANLINE)
            + u64::from(crate::ppu::VBLANK_EVENT_DOT);

        for _ in 0..ticks_to_vblank_event {
            bus.tick_ppu();
        }

        bus.tick_ppu();

        assert!(bus.ppu().vblank_flag());

        let status = bus.read(0x200A);

        assert_ne!(status & crate::ppu::STATUS_VBLANK, 0);
        assert!(!bus.ppu().vblank_flag());
    }

    #[test]
    fn mirrored_ppuctrl_write_can_trigger_immediate_nmi_edge() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        let ticks_to_vblank_event = u64::from(crate::ppu::NTSC_DOTS_PER_SCANLINE)
            * u64::from(crate::ppu::NTSC_VBLANK_START_SCANLINE)
            + u64::from(crate::ppu::VBLANK_EVENT_DOT);

        for _ in 0..ticks_to_vblank_event {
            bus.tick_ppu();
        }

        bus.tick_ppu();
        assert!(bus.ppu().vblank_flag());

        bus.write(0x2008, crate::ppu::CTRL_NMI_ENABLE);

        assert!(bus.ppu().nmi_enabled());
        assert!(bus.take_ppu_nmi_edge_pending());
        assert!(!bus.take_ppu_nmi_edge_pending());
    }

    #[test]
    fn mirrored_non_ppuctrl_write_does_not_change_ppuctrl() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x2000, 0x80);
        bus.write(0x2009, 0xFF);
        bus.write(0x3FFF, 0xAA);

        assert_eq!(bus.ppu().ctrl(), 0x80);
    }

    #[test]
    fn ppudata_sequential_writes_store_bytes_and_advance_v() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(PPUADDR, 0x20);
        bus.write(PPUADDR, 0x00);

        bus.write(PPUDATA, 0x11);
        bus.write(PPUDATA, 0x22);
        bus.write(PPUDATA, 0x33);

        assert_eq!(bus.ppu_memory_read(0x2000), 0x11);
        assert_eq!(bus.ppu_memory_read(0x2001), 0x22);
        assert_eq!(bus.ppu_memory_read(0x2002), 0x33);
        assert_eq!(bus.ppu().current_vram_address(), 0x2003);
    }

    #[test]
    fn ppudata_write_to_chr_rom_keeps_value_but_advances_v() {
        let mut rom = build_nrom_rom(1);
        let chr_start = INES_HEADER_SIZE + PRG_ROM_BANK_SIZE;
        rom[chr_start] = 0x5A;

        let mut bus = build_test_bus(&rom);
        let before = bus.ppu_memory_read(0x0000);

        bus.write(PPUADDR, 0x00);
        bus.write(PPUADDR, 0x00);

        bus.write(PPUDATA, before.wrapping_add(1));

        let after = bus.ppu_memory_read(0x0000);

        assert_eq!(after, before);
        assert_eq!(bus.ppu().current_vram_address(), 0x0001);
    }

    #[test]
    fn bus_writes_ppuscroll_and_status_resets_write_toggle() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        // First write to PPUSCROLL sets coarse X and fine X.
        bus.write(PPUSCROLL, 0x25);

        assert_eq!(bus.ppu().temporary_coarse_x(), 4);
        assert_eq!(bus.ppu().fine_x_scroll(), 5);
        assert!(bus.ppu().write_toggle_is_second());

        // Reading PPUSTATUS resets the shared PPUSCROLL/PPUADDR write toggle.
        let _ = bus.read(PPUSTATUS);

        assert!(!bus.ppu().write_toggle_is_second());

        // $200D mirrors $2005, so this is a new first write.
        bus.write(0x200D, 0x12);

        assert_eq!(bus.ppu().temporary_coarse_x(), 2);
        assert_eq!(bus.ppu().fine_x_scroll(), 2);
        assert!(bus.ppu().write_toggle_is_second());

        // The second write sets coarse Y and fine Y.
        bus.write(PPUSCROLL, 0xA6);

        assert_eq!(bus.ppu().temporary_coarse_y(), 20);
        assert_eq!(bus.ppu().temporary_fine_y(), 6);
        assert!(!bus.ppu().write_toggle_is_second());
    }

    #[test]
    fn write_2001_write_ppumask() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x2001, 0x18);

        assert_eq!(bus.ppu().mask(), 0x18);

        assert!(bus.ppu().rendering_enabled());

        assert!(bus.ppu().background_rendering_enabled());

        assert!(bus.ppu().sprite_rendering_enabled());
    }

    #[test]
    fn write_2009_write_ppumask() {
        let rom = build_nrom_rom(1);
        let mut bus = build_test_bus(&rom);

        bus.write(0x2009, 0x18);

        assert_eq!(bus.ppu().mask(), 0x18);

        assert!(bus.ppu().rendering_enabled());

        assert!(bus.ppu().background_rendering_enabled());

        assert!(bus.ppu().sprite_rendering_enabled());
    }

    #[test]
    fn cpu_bus_ppu_tick_reads_chr_during_sprite_fetch() {
        let mut bus =
            build_test_bus_with_chr_ram();

        // Pattern tile 0, row 0.
        bus.ppu_memory_write(
            0x0000,
            0b1010_0101,
        );

        bus.ppu_memory_write(
            0x0008,
            0b0101_1010,
        );

        // Sprite 0:
        //
        // Y
        // tile
        // attributes
        // X
        bus.write(
            0x2003,
            0x00,
        );

        bus.write(
            0x2004,
            0x00,
        );

        bus.write(
            0x2004,
            0x00,
        );

        bus.write(
            0x2004,
            0x00,
        );

        bus.write(
            0x2004,
            20,
        );

        // Enable sprite rendering.
        bus.write(
            0x2001,
            crate::ppu::MASK_SHOW_SPRITES,
        );

        // Starting at scanline 0 dot 0.
        //
        // Process through dot 264 so slot 0
        // pattern-high fetch has completed.
        for _ in 0..265 {
            let _ =
                bus.tick_ppu();
        }

        assert_eq!(
            bus.ppu()
                .fetched_sprite_pattern_low(
                    0,
                ),
            0b1010_0101
        );

        assert_eq!(
            bus.ppu()
                .fetched_sprite_pattern_high(
                    0,
                ),
            0b0101_1010
        );

        assert!(
            bus.ppu()
                .fetched_sprite_active(
                    0,
                )
        );

    }

    #[test]
    fn frame_ready_latch_and_take_once() {
        let mut bus =
            build_test_bus_with_chr_ram();

        bus.frame_ready_pending =
            true;

        assert!(
            bus.take_frame_ready()
        );

        assert!(
            !bus.take_frame_ready()
        );
    }

    #[test]
    fn cpu_bus_reads_player_one_from_4016() {
        let mut bus =
            build_test_bus_with_chr_ram();

        let mut state =
            ControllerState::default();

        state.set(
            NesButton::A,
            true,
        );

        bus.set_controller_1_state(
            state,
        );

        bus.write(
            0x4016,
            1,
        );

        bus.write(
            0x4016,
            0,
        );

        assert_eq!(
            bus.read(0x4016),
            0x41
        );

        // B is not held.
        assert_eq!(
            bus.read(0x4016),
            0x40
        );
    }

    
}
