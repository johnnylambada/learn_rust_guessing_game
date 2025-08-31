// No longer need Ui trait or UiError
use crossterm::style::Stylize;
use std::io::{stdout, Write};

pub struct FancyTerminalUi;


impl FancyTerminalUi {
    fn info(&self, msg: &str) {
        writeln!(stdout(), "{}", msg.grey()).unwrap();
    }
    fn error(&self, msg: &str) {
        writeln!(stdout(), "{}", msg.red()).unwrap();
    }
    fn success(&self, msg: &str) {
        writeln!(stdout(), "{}", msg.green()).unwrap();
    }
    fn get_guess(&self) -> Result<u32, ()> {
        let mut s = String::new();
        match std::io::stdin().read_line(&mut s) {
            Ok(0) => Err(()), // EOF or quit
            Ok(_) => match s.trim().parse::<u32>() {
                Ok(num) => Ok(num),
                Err(_) => {
                    self.error("Please type a valid number!");
                    Err(())
                },
            },
            Err(_) => Err(()),
        }
    }

    fn game_loop(&self, game: &mut crate::game::Game) {
        self.info("Guess the number!");
        loop {
            self.info("Please input your guess.");
            let guess = match self.get_guess() {
                Ok(n) => n,
                Err(_) => {
                    self.error("\nEOF or input error. Exiting.");
                    break;
                }
            };
            match game.guess(guess) {
                crate::game::GameState::TooSmall => self.error("Too small!"),
                crate::game::GameState::TooBig => self.error("Too big!"),
                crate::game::GameState::Correct => {
                    self.success("You got it!");
                    break;
                },
                crate::game::GameState::Invalid => {
                    self.error("Enter a number between 1 and 100.");
                },
                crate::game::GameState::Quit => {
                    self.error("Quitting game.");
                    break;
                }
            }
        }
    }

    pub fn start() {
        use std::thread;
        let handle = thread::spawn(|| {
            let ui = FancyTerminalUi;
            let mut game = crate::game::Game::new();
            ui.game_loop(&mut game);
        });
        handle.join().unwrap();
    }
}