use rand::Rng;
use pico_args::Arguments;
use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::terminal_ui::TerminalUi;
use gussing_game::game::Game;

fn main() {
    let mut pargs = Arguments::from_env();

    let ui: Box<dyn gussing_game::ui::Ui> = match pargs
        .opt_value_from_str::<[&str; 2], String>(["-u", "--ui"])
        .unwrap_or(None)
        .as_deref()
    {
        Some(s) if s.eq_ignore_ascii_case("plain") => Box::new(TerminalUi),
        _ => Box::new(FancyTerminalUi), // default or invalid value -> fancy
    };

    let secret_number = rand::thread_rng().gen_range(1..=100);
    let game = Game::new(secret_number, &*ui);
    game.run();
}
