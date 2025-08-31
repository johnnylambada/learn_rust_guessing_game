use gussing_game::fancy_terminal_ui::FancyTerminalUi;
use gussing_game::game::Game;

fn main() {

    let mut game = Game::new();

    // Only FancyTerminalUi is available now
    FancyTerminalUi.run_game_loop(&mut game);
}
