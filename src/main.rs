use gussing_game::game_ui::GameUI;
use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::egui_ui::EguiUi;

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
