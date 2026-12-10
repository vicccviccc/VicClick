#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod model;
#[cfg(windows)] mod win;
#[cfg(windows)] mod engine;
#[cfg(windows)] mod theme;
#[cfg(windows)] mod ui;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([520.0, 620.0]).with_min_inner_size([470.0, 510.0]),
        ..Default::default()
    };
    eframe::run_native("VicClick", options, Box::new(|cc| Ok(Box::new(ui::VicClick::new(cc)))))
}
#[cfg(not(windows))]
fn main() { eprintln!("VicClick funciona no Windows. Use cargo test para testar o modelo."); }
