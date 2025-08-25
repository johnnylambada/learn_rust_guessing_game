

use rand::Rng;
use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::terminal_ui::TerminalUi;
use gussing_game::game::Game;

fn parse_ui_type() -> String {
    let mut ui_type = "fancy".to_string();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-u" | "--ui" => {
                if i + 1 < args.len() {
                    let t = args[i + 1].to_lowercase();
                    if t == "plain" || t == "fancy" {
                        ui_type = t;
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    ui_type
}

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let ui_type = parse_ui_type();
    let ui: Box<dyn gussing_game::ui::Ui> = match ui_type.as_str() {
        "plain" => Box::new(TerminalUi),
        _ => Box::new(FancyTerminalUi),
    };
    let game = Game::new(secret_number, &*ui);
    game.run();
}