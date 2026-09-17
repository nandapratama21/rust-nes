use crate::bus::CpuBus;
use crate::cpu::Cpu;

pub const NTSC_PPU_CYCLES_PER_CPU_CYCLE: u64 = 3;

// in NTSC, 1 scanline = 341 PPU clocks, but in rendering enabled, in
// odd frames, the last scanline has 340 PPU clocks. So
// Skipping pre-render scanline
// 1 dot is 1 PPU clocks
pub const NTSC_PPU_DOTS_PER_SCANLINE: u64 = 341;
pub const NTSC_PPU_SCANLINES_PER_FRAME: u64 = 262;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
enum CpuCyclePhase {
    Get,
    Put,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CycleScheduler {
    total_cpu_cycles: u64,
    total_ppu_cycles: u64,
}

impl CycleScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total_cpu_cycles(&self) -> u64 {
        self.total_cpu_cycles
    }

    pub fn total_ppu_cycles(&self) -> u64 {
        self.total_ppu_cycles
    }

    pub const fn ppu_cycles_for_cpu_cycles(cpu_cycles: u64) -> u64 {
        cpu_cycles * NTSC_PPU_CYCLES_PER_CPU_CYCLE
    }

    fn next_cpu_cycle_phase(
        &self,
    ) -> CpuCyclePhase {
        if self.total_cpu_cycles
            % 2
            == 0
        {
            CpuCyclePhase::Get
        } else {
            CpuCyclePhase::Put
        }
    }

    fn advance_dma_stall_cycle(
        &mut self,
        cpu: &mut Cpu,
        bus: &mut CpuBus,
    ) {
        self.advance_system_one_cpu_cycle(
            cpu,
            bus,
        );
    }

    pub fn run_pending_oam_dma(
        &mut self,
        cpu: &mut Cpu,
        bus: &mut CpuBus,
    ) -> Option<u16> {
        let page =
            bus.take_oam_dma_request()?;

        let start_cycles =
            self.total_cpu_cycles;

        // DMA must first halt the CPU.
        self.advance_dma_stall_cycle(
            cpu,
            bus,
        );

        // Optional alignment so that source
        // reads begin on a Get phase.
        let _aligned =
            self.align_oam_dma_for_get_cycle(
                cpu,
                bus,
            );

        for offset in 0u16..=0x00FF {
            let source_address =
                (u16::from(page) << 8)
                | offset;

            // GET cycle: source read.
            let value =
                bus.oam_dma_read(
                    source_address,
                );

            self.advance_dma_stall_cycle(
                cpu,
                bus,
            );

            // PUT cycle: OAM write.
            bus.oam_dma_write(
                value,
            );

            self.advance_dma_stall_cycle(
                cpu,
                bus,
            );
        }

        let elapsed =
            self.total_cpu_cycles
                - start_cycles;

        Some(
            elapsed as u16,
        )
    }

    pub fn forward_bus_events(cpu: &mut Cpu, bus: &mut CpuBus) {
        if bus.take_ppu_nmi_edge_pending() {
            cpu.request_nmi();
        }
    }

    fn advance_system_one_cpu_cycle(
        &mut self,
        cpu: &mut Cpu,
        bus: &mut CpuBus,
    ) {
        self.total_cpu_cycles += 1;

        for _ in
            0..NTSC_PPU_CYCLES_PER_CPU_CYCLE
        {
            let _events =
                bus.tick_ppu();

            Self::forward_bus_events(
                cpu,
                bus,
            );

            self.total_ppu_cycles += 1;
        }
    }

    fn align_oam_dma_for_get_cycle(
        &mut self,
        cpu: &mut Cpu,
        bus: &mut CpuBus,
    ) -> bool {
        if self.next_cpu_cycle_phase()
            == CpuCyclePhase::Get
        {
            false
        } else {
            self.advance_dma_stall_cycle(
                cpu,
                bus,
            );

            true
        }
    }

    pub fn advance_one_cpu_cycle(
        &mut self,
        cpu: &mut Cpu,
        bus: &mut CpuBus,
    ) -> u8 {
        Self::forward_bus_events(
            cpu,
            bus,
        );

        self.advance_system_one_cpu_cycle(
            cpu,
            bus,
        );

        NTSC_PPU_CYCLES_PER_CPU_CYCLE
            as u8
    }

    pub fn advance_cpu_cycles(&mut self, cpu: &mut Cpu, bus: &mut CpuBus, cpu_cycles: u8) -> u64 {
        for _ in 0..cpu_cycles {
            self.advance_one_cpu_cycle(cpu, bus);
        }

        u64::from(cpu_cycles) * NTSC_PPU_CYCLES_PER_CPU_CYCLE
    }

    pub fn reset_counters(&mut self) {
        self.total_cpu_cycles = 0;
        self.total_ppu_cycles = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cartridge::{
        CHR_ROM_BANK_SIZE, INES_HEADER_SIZE, PRG_ROM_BANK_SIZE, parse_cartridge,
    };

    fn build_test_bus() -> CpuBus {
        let mut rom = vec![0; INES_HEADER_SIZE + PRG_ROM_BANK_SIZE + CHR_ROM_BANK_SIZE];

        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;
        rom[4] = 1;
        rom[5] = 1;

        let cartridge = parse_cartridge(&rom).expect("test ROM should be valid");

        CpuBus::new(cartridge)
    }

    fn advance_ppu_ticks(bus: &mut CpuBus, ticks: u64) {
        for _ in 0..ticks {
            bus.tick_ppu();
        }
    }

    #[test]
    fn scheduler_starts_from_zero_cycles() {
        let scheduler = CycleScheduler::new();

        assert_eq!(scheduler.total_cpu_cycles(), 0);

        assert_eq!(scheduler.total_ppu_cycles(), 0);
    }

    #[test]
    fn dma_cpu_cycle_phase_alternates_between_get_and_put() {
        let mut scheduler = CycleScheduler::new();

        assert_eq!(
            scheduler.next_cpu_cycle_phase(),
            CpuCyclePhase::Get,
        );

        scheduler.total_cpu_cycles = 1;

        assert_eq!(
            scheduler.next_cpu_cycle_phase(),
            CpuCyclePhase::Put,
        );

        scheduler.total_cpu_cycles = 2;

        assert_eq!(
            scheduler.next_cpu_cycle_phase(),
            CpuCyclePhase::Get,
        );
    }

    #[test]
    fn oam_dma_preserves_oam_address_after_full_page_transfer() {
        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();
        let mut scheduler = CycleScheduler::new();

        bus.write(0x0200, 0x11);
        bus.write(0x0201, 0x22);
        bus.write(0x0202, 0x20);
        bus.write(0x0203, 0x44);

        bus.write(0x2003, 0x40);
        bus.write(0x4014, 0x02);

        scheduler
            .run_pending_oam_dma(
                &mut cpu,
                &mut bus,
            )
            .unwrap();

        assert_eq!(bus.ppu().oam_byte(0x40), 0x11);
        assert_eq!(bus.ppu().oam_byte(0x41), 0x22);
        assert_eq!(bus.ppu().oam_byte(0x42), 0x20);
        assert_eq!(bus.ppu().oam_byte(0x43), 0x44);

        assert_eq!(
            bus.ppu()
                .oam_addr(),
            0x40,
        );
    }

    #[test]
    fn one_cpu_cycle_advances_three_ppu_cycles() {
        let mut scheduler = CycleScheduler::new();

        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();

        let ppu_cycles = scheduler.advance_one_cpu_cycle(&mut cpu, &mut bus);

        assert_eq!(ppu_cycles, 3);

        assert_eq!(scheduler.total_cpu_cycles(), 1);

        assert_eq!(scheduler.total_ppu_cycles(), 3);
    }

    #[test]
    fn ntsc_cpu_cycles_advances_ppu_cycles_with_ratio_of_three() {
        let mut scheduler = CycleScheduler::new();

        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();

        let ppu_cycles = scheduler.advance_cpu_cycles(&mut cpu, &mut bus, 6);

        assert_eq!(ppu_cycles, 18);

        assert_eq!(scheduler.total_cpu_cycles(), 6);

        assert_eq!(scheduler.total_ppu_cycles(), 18);
    }

    #[test]
    fn reset_counters_returns_clock_to_zero() {
        let mut scheduler = CycleScheduler::new();

        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();

        scheduler.advance_cpu_cycles(&mut cpu, &mut bus, 10);

        assert_eq!(scheduler.total_cpu_cycles(), 10);

        assert_eq!(scheduler.total_ppu_cycles(), 30);

        scheduler.reset_counters();

        assert_eq!(scheduler.total_cpu_cycles(), 0);

        assert_eq!(scheduler.total_ppu_cycles(), 0);
    }

    #[test]
    fn ppu_cycle_conversion_uses_three_ppu_cycles_per_cpu_cycle() {
        assert_eq!(
            CycleScheduler::ppu_cycles_for_cpu_cycles(0),
            0,
        );

        assert_eq!(
            CycleScheduler::ppu_cycles_for_cpu_cycles(7),
            21,
        );
    }

    #[test]
    fn pending_dma_returns_none_without_changing_scheduler_counters() {
        let mut scheduler = CycleScheduler::new();
        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();

        assert_eq!(
            scheduler.run_pending_oam_dma(
                &mut cpu,
                &mut bus,
            ),
            None,
        );

        assert_eq!(scheduler.total_cpu_cycles(), 0);
        assert_eq!(scheduler.total_ppu_cycles(), 0);
    }

    #[test]
    fn dma_alignment_adds_a_cycle_when_starting_on_put_phase() {
        let mut scheduler = CycleScheduler::new();
        let mut cpu = Cpu::new();
        let mut bus = build_test_bus();

        assert!(!scheduler.align_oam_dma_for_get_cycle(
            &mut cpu,
            &mut bus,
        ));

        scheduler.total_cpu_cycles = 1;

        assert!(scheduler.align_oam_dma_for_get_cycle(
            &mut cpu,
            &mut bus,
        ));

        assert_eq!(scheduler.total_cpu_cycles(), 2);
    }

    #[test]
    fn ppu_event_without_nmi_edge_does_not_request_nmi_to_cpu() {
        let mut cpu = Cpu::new();

        let mut bus = build_test_bus();

        assert!(!cpu.nmi_pending());

        // NMI Enable outside of VBlank.
        // This does not generate an edge yet.
        bus.write(0x2000, crate::ppu::CTRL_NMI_ENABLE);

        CycleScheduler::forward_bus_events(&mut cpu, &mut bus);

        assert!(!cpu.nmi_pending());
    }

    #[test]
    fn nmi_edge_ppu_latches_pending_nmi_cpu() {
        let mut cpu = Cpu::new();

        let mut bus = build_test_bus();

        // Enter VBlank state, but NMI is disabled.
        // This should not generate an NMI edge yet.
        advance_ppu_ticks(&mut bus, u64::from(NTSC_PPU_DOTS_PER_SCANLINE) * 241);

        // Move from 241,0 to the event position 241,1.
        bus.tick_ppu();

        // Process 241,1.
        let events = bus.tick_ppu();

        assert!(events.vblank_started());

        assert!(!events.nmi_edge());

        assert!(bus.ppu().vblank_flag());

        assert!(!cpu.nmi_pending());

        // Enable NMI ketika VBlank sudah aktif.
        bus.write(0x2000, crate::ppu::CTRL_NMI_ENABLE);

        CycleScheduler::forward_bus_events(&mut cpu, &mut bus);

        assert!(cpu.nmi_pending());
    }

    #[test]
    fn scheduler_forwards_vblank_nmi_edge_to_cpu() {
        let mut scheduler = CycleScheduler::new();

        let mut cpu = Cpu::new();

        let mut bus = build_test_bus();

        bus.write(0x2000, crate::ppu::CTRL_NMI_ENABLE);
        CycleScheduler::forward_bus_events(&mut cpu, &mut bus);

        assert!(!cpu.nmi_pending());

        // PPU 241,0.
        advance_ppu_ticks(&mut bus, u64::from(NTSC_PPU_DOTS_PER_SCANLINE) * 241);

        assert_eq!(bus.ppu().scanline(), 241);

        assert_eq!(bus.ppu().dot(), 0);

        scheduler.advance_one_cpu_cycle(&mut cpu, &mut bus);

        assert_eq!(bus.ppu().scanline(), 241);

        assert_eq!(bus.ppu().dot(), 3);

        assert!(bus.ppu().vblank_flag());

        assert!(bus.ppu().nmi_line_asserted());

        assert!(cpu.nmi_pending());
    }
}
