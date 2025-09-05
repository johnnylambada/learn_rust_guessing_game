mod egui_ui;
mod fancy_terminal_ui;

use egui_ui::EguiUi;
use fancy_terminal_ui::FancyTerminalUi;
use common::game_ui::GameUI;

fn main() {
    let mut args = std::env::args();
    let _exe = args.next(); // skip executable name
    let ui: Box<dyn GameUI> = match args.next().as_deref() {
        Some("--gui") | Some("gui") => Box::new(EguiUi::new()),
        _ => Box::new(FancyTerminalUi::new()),
    };
    if let Err(e) = ui.start() {
        eprintln!("Error: {e}");
    }
}
