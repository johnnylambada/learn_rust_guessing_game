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
