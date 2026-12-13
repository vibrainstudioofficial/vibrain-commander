#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod action;
mod app;
mod config;
mod fs;
mod keymap;
mod sftp;
mod state;
mod theme;
mod ui;
mod updater;

use app::CommanderApp;
use std::sync::Arc;

pub const LOGO_PNG_BYTES: &[u8] = include_bytes!("../assets/logo_icon.png");

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(LOGO_PNG_BYTES).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Vibrain Commander")
        .with_inner_size([1280.0, 780.0])
        .with_min_inner_size([840.0, 520.0]);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Vibrain Commander",
        options,
        Box::new(|cc| Ok(Box::new(CommanderApp::new(cc)))),
    )
}
