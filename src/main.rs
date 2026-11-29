mod app;
mod chapters;
mod fonts;
mod icon;
mod manga;
mod media;
mod reader;
mod themes;
mod update;
mod util;
mod youtube;

use app::BiblioApp;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "bench" {
        std::process::exit(util::run_bench(&args[2..]));
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Biblio")
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([820.0, 560.0])
            .with_icon(icon::window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Biblio",
        native_options,
        Box::new(|cc| Ok(Box::new(BiblioApp::new(cc)))),
    )
}
