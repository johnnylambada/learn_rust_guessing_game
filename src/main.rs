use rand::Rng;
use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::game::Game;

fn main() {

    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut game = Game::new(secret_number);

    // Only FancyTerminalUi is available now
    FancyTerminalUi.run_game_loop(&mut game);
}
