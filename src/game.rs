#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Ui, UiError};


    use std::cell::RefCell;

    struct MockUi {
        guesses: RefCell<Vec<u32>>,
        outputs: RefCell<Vec<String>>,
    }

    impl MockUi {
        fn new(guesses: Vec<u32>) -> Self {
            MockUi {
                guesses: RefCell::new(guesses),
                outputs: RefCell::new(Vec::new()),
            }
        }
    }

    impl Ui for MockUi {
        fn write_output(&self, msg: &str) {
            self.outputs.borrow_mut().push(msg.to_string());
        }
        fn get_guess(&self) -> Result<u32, UiError> {
            let mut guesses = self.guesses.borrow_mut();
            if guesses.is_empty() {
                Err(UiError::Quit)
            } else {
                Ok(guesses.remove(0))
            }
        }
    }

    #[test]
    fn test_game_correct_guess_first_try() {
        let mut mock_ui = MockUi::new(vec![50]);
        let game = Game::new(50, &mock_ui);
        game.run();
        let expected = vec![
            "Guess the number!",
            "Please input your guess.",
            "You got it!"
        ];
    assert_eq!(*mock_ui.outputs.borrow(), expected);
    }
}
use crate::ui::{Ui, UiError};
use std::cmp::Ordering;

pub struct Game<'a> {
    secret_number: u32,
    ui: &'a dyn Ui,
}

impl<'a> Game<'a> {
    pub fn new(secret_number: u32, ui: &'a dyn Ui) -> Self {
        Game { secret_number, ui }
    }

    pub fn run(&self) {
        self.ui.write_output("Guess the number!");
        loop {
            self.ui.write_output("Please input your guess.");
            let guess = match self.ui.get_guess() {
                Ok(n) => n,
                Err(UiError::Parse) => continue,
                Err(_) => {
                    self.ui.write_output("\nEOF or input error. Exiting.");
                    break;
                }
            };
            if !(1..=100).contains(&guess) {
                self.ui.write_output("Enter a number between 1 and 100.");
                continue;
            }
            match guess.cmp(&self.secret_number) {
                Ordering::Less => self.ui.write_output("Too small!"),
                Ordering::Greater => self.ui.write_output("Too big!"),
                Ordering::Equal => {
                    self.ui.write_output("You got it!");
                    break;
                },
            }
        }
    }
}
