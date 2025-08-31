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

    pub fn start() {
        use std::thread;
        let handle = thread::spawn(|| {
            let ui = FancyTerminalUi;
            let mut game = crate::game::Game::new();
            ui.info("Guess the number!");
            loop {
                ui.info("Please input your guess.");
                let guess = match ui.get_guess() {
                    Ok(n) => n,
                    Err(_) => {
                        ui.error("\nEOF or input error. Exiting.");
                        break;
                    }
                };
                match game.guess(guess) {
                    crate::game::GameState::TooSmall => ui.error("Too small!"),
                    crate::game::GameState::TooBig => ui.error("Too big!"),
                    crate::game::GameState::Correct => {
                        ui.success("You got it!");
                        break;
                    },
                    crate::game::GameState::Invalid => {
                        ui.error("Enter a number between 1 and 100.");
                    },
                    crate::game::GameState::Quit => {
                        ui.error("Quitting game.");
                        break;
                    }
                }
            }
        });
        handle.join().unwrap();
    }
}


// ...existing code...
