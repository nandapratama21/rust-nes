use std::env;
use std::fs;
use std::path::Path;

use rust_nes::bus::CpuBus;
use rust_nes::cartridge::parse_cartridge;
use rust_nes::cpu::Cpu;
use rust_nes::frontend::sdl::{
    create_frame_texture,
    SdlFrontend,
};
use rust_nes::scheduler::CycleScheduler;
use rust_nes::host_pacer::HostPacer;

fn main() -> Result<(), String> {
    let Some(rom_path) = env::args_os().nth(1) else {
        eprintln!("Usage:");
        eprintln!("  cargo run -- <path-to-rom.nes>");
        return Ok(());
    };

    let rom_bytes = match fs::read(&rom_path) {
        Ok(bytes) => bytes,

        Err(error) => {
            eprintln!(
                "Failed to read '{}': {error}",
                Path::new(&rom_path).display()
            );

            return Ok(());
        }
    };

    let cartridge = match parse_cartridge(&rom_bytes) {
        Ok(cart) => cart,
        Err(error) => {
            eprintln!(
                "Failed to parse '{}': {error}",
                Path::new(&rom_path).display()
            );
            return Ok(());
        }
    };

    let mut frontend =
        SdlFrontend::new()?;

    let texture_creator =
        frontend.texture_creator();

    let mut texture =
        create_frame_texture(
            &texture_creator,
        )?;

    let mut pacer =
        HostPacer::new();

    println!("Valid iNES Header: {}", Path::new(&rom_path).display());

    let header = cartridge.header();

    println!(
        "PRG-ROM : {} bank, {} byte",
        header.prg_rom_banks,
        header.prg_rom_size()
    );

    println!(
        "CHR-ROM : {} bank, {} byte",
        header.chr_rom_banks,
        header.chr_rom_size()
    );

    println!("Mapper  : {}", header.mapper_id);
    println!("Mirroring: {:?}", header.mirroring);

    println!(
        "Battery-backed RAM: {}",
        if header.has_battery_backed_ram {
            "available"
        } else {
            "not available"
        }
    );

    println!(
        "Trainer: {}",
        if header.has_trainer {
            "available"
        } else {
            "not available"
        }
    );

    println!();

    let mut cpu = Cpu::new();
    let mut bus = CpuBus::new(cartridge);
    let mut scheduler = CycleScheduler::new();

    cpu.reset(&mut bus);

    let mut input_poll_counter = 0u64;

    'main: loop {
        input_poll_counter +=
            1;

        if input_poll_counter
            >= 1024
        {
            input_poll_counter =
                0;

            let input =
                frontend.poll_input();

            if input.quit() {
                break 'main;
            }

            bus.set_controller_1_state(
                input.controller_1(),
            );
        }

        let cpu_cycles = cpu
            .step(&mut bus)
            .map_err(|error| error.to_string())?;

        scheduler.advance_cpu_cycles(
            &mut cpu,
            &mut bus,
            cpu_cycles,
        );

        let _ = scheduler.run_pending_oam_dma(
            &mut cpu,
            &mut bus,
        );

        if bus.take_frame_ready() {
            pacer.sync(
                scheduler
                    .total_ppu_cycles(),
            );

            frontend.present(
                &mut texture,
                bus.framebuffer(),
            )?;

        }
    }

    Ok(())
}
