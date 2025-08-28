use crate::ui::{Ui, UiError};

pub struct TerminalUi;

impl Ui for TerminalUi {
    fn info(&self, msg: &str) {
        println!("{}", msg);
    }
    fn error(&self, msg: &str) {
        println!("{}", msg);
    }
    fn success(&self, msg: &str) {
        println!("{}", msg);
    }
    fn get_guess(&self) -> Result<u32, UiError> {
        let mut s = String::new();
        match std::io::stdin().read_line(&mut s) {
            Ok(0) => Err(UiError::Quit), // EOF
            Ok(_) => match s.trim().parse::<u32>() {
                Ok(num) => Ok(num),
                Err(_) => {
                    self.error("Please type a valid number!");
                    Err(UiError::Parse)
                },
            },
            Err(_) => Err(UiError::Io),
        }
    }
}

impl TerminalUi {
    pub fn run_game_loop(&self, game: &mut crate::game::Game) {
        self.info("Guess the number!");
        loop {
            self.info("Please input your guess.");
            let guess = match self.get_guess() {
                Ok(n) => n,
                Err(UiError::Parse) => {
                    self.error("Please type a valid number!");
                    continue;
                },
                Err(UiError::Quit) => {
                    self.error("\nEOF or input error. Exiting.");
                    break;
                },
                Err(_) => {
                    self.error("Unknown input error. Exiting.");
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
}
