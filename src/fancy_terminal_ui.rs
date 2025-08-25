use crate::ui::{Ui, UiError};
use crossterm::style::Stylize;

pub struct FancyTerminalUi;

impl Ui for FancyTerminalUi {
    fn info(&self, msg: &str) {
        use std::io::{stdout, Write};
        writeln!(stdout(), "{}", msg.grey()).unwrap();
    }
    fn error(&self, msg: &str) {
        use std::io::{stdout, Write};
        writeln!(stdout(), "{}", msg.red()).unwrap();
    }
    fn success(&self, msg: &str) {
        use std::io::{stdout, Write};
        writeln!(stdout(), "{}", msg.green()).unwrap();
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
