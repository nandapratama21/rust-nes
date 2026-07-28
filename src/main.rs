use std::env;
use std::fs;
use std::path::Path;

use rust_nes::cartridge::parse_cartridge;

fn main() {
    let Some(rom_path) = env::args_os().nth(1) else {
        eprintln!("Usage:");
        eprintln!("  cargo run -- <path-to-rom.nes>");
        return;
    };

    let rom_bytes = match fs::read(&rom_path) {
        Ok(bytes) => bytes,

        Err(error) => {
            eprintln!(
                "Failed to read '{}': {error}",
                Path::new(&rom_path).display()
            );

            return;
        }
    };

    let cartridge = match parse_cartridge(&rom_bytes) {
        Ok(cart) => cart,
        Err(error) => {
            eprintln!(
                "Failed to parse '{}': {error}",
                Path::new(&rom_path).display()
            );
            return;
        }
    };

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
}
