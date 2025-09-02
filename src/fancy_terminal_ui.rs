use crate::game::{Game, GameState};
use crate::game_ui::GameUI;
use crossterm::style::Stylize;
use std::io::{Write, stdout};

pub struct FancyTerminalUi;

impl GameUI for FancyTerminalUi {
    fn start() -> Result<(), Box<dyn std::error::Error>> {
        use std::thread;
        let handle = thread::spawn(|| {
            let ui = FancyTerminalUi;
            let mut game = Game::new();
            ui.game_loop(&mut game);
        });
        handle.join().unwrap();
        Ok(())
    }
}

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
                }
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
                GameState::TooSmall => self.error("Too small!"),
                GameState::TooBig => self.error("Too big!"),
                GameState::Correct => {
                    self.success("You got it!");
                    break;
                }
                GameState::Invalid => {
                    self.error("Enter a number between 1 and 100.");
                }
                GameState::Quit => {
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
            let mut game = Game::new();
            ui.game_loop(&mut game);
        });
        handle.join().unwrap();
    }
}
