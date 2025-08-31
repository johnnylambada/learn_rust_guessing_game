use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::gui_game;

fn main() {
    let mut args = std::env::args();
    let _exe = args.next(); // skip executable name
    match args.next().as_deref() {
        Some("--gui") | Some("gui") => {
            // Run GUI version
            if let Err(e) = gui_game::run_gui() {
                eprintln!("GUI error: {e}");
            }
        }
        _ => {
            // Run terminal version
            FancyTerminalUi::start();
        }
    }
}
