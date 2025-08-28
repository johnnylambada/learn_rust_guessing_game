use crate::ui::{Ui, UiError};
use std::cmp::Ordering;

pub struct Game<'a> {
    secret_number: u32,
    ui: &'a dyn Ui,
    guesses: i32,
}

impl<'a> Game<'a> {
    pub fn new(secret_number: u32, ui: &'a dyn Ui) -> Self {
        Game { secret_number, ui, guesses: 0 }
    }

    pub fn run(&mut self) {
        self.ui.info("Guess the number!");
        loop {
            self.ui.info("Please input your guess.");
            let guess = match self.ui.get_guess() {
                Ok(n) => n,
                Err(UiError::Parse) => continue,
                Err(_) => {
                    self.ui.error("\nEOF or input error. Exiting.");
                    break;
                }
            };
            self.guesses += 1;
            if !(1..=100).contains(&guess) {
                self.ui.error("Enter a number between 1 and 100.");
                continue;
            }
            match guess.cmp(&self.secret_number) {
                Ordering::Less => self.ui.error("Too small!"),
                Ordering::Greater => self.ui.error("Too big!"),
                Ordering::Equal => {
                    self.ui.success("You got it!");
                    break;
                },
            }
        }
    }
}
