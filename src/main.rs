
use rand::Rng;
mod ui;
mod game;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let terminal_ui = ui::TerminalUi;
    let game = game::Game::new(secret_number, &terminal_ui);
    game.run();
}