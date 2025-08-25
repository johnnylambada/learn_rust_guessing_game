
use rand::Rng;
use gussing_game::terminal_ui::TerminalUi;
use gussing_game::game::Game;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let terminal_ui = TerminalUi;
    let game = Game::new(secret_number, &terminal_ui);
    game.run();
}