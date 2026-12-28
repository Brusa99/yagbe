// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Simone Brusatin <simone.brusatin@gmail.com>

use std::path::Path;

use clap::Parser;
use eframe::egui;

use yagbe::app::EmulatorApp;
use yagbe::emulator::{Emulator, XRES, YRES};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// ROM to load (required in headless mode).
    #[arg(required_if_eq("headless", "true"))]
    rom: Option<String>,

    /// Emulation speed in hundredths. I.e.: 100 means 1x, 125 means 1.25x.
    #[arg(short, long, default_value = "100")]
    speed: u32,

    /// Run in headless mode.
    #[arg(long, default_value = "false")]
    headless: bool,
}

fn main() -> eframe::Result<()> {
    // Parse args
    let args = Args::parse();

    // Init
    let emulator = match args.rom.as_ref() {
        None => None,
        Some(path) => match Emulator::build(Path::new(&path)) {
            Ok(emulator) => Some(emulator),
            Err(err) => {
                eprintln!("Failed to initialize emulator: {}", err);
                None
            }
        },
    };

    // Main Loop
    if args.headless {
        let mut emulator = emulator.expect("ROM argument is required in headless mode");
        while !emulator.is_stopped() {
            emulator.step();
        }

        // Exit when stopped. We might consider auto resuming here
        println!("\nEmulator stopped");
        Ok(())
    } else {
        let native_options = {
            let scale = 4;
            let display_size = [(XRES * scale) as f32, (YRES * scale) as f32];
            eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default().with_inner_size(display_size),
                ..Default::default()
            }
        };

        eframe::run_native(
            "Gameboy",
            native_options,
            Box::new(|cc| Ok(Box::new(EmulatorApp::new(cc, emulator, args.speed)))),
        )
    }
}
