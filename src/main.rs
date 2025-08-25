
use rand::Rng;
use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::game::Game;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let ui = FancyTerminalUi;
    let game = Game::new(secret_number, &ui);
    game.run();
}