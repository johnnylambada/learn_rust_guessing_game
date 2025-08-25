use crate::ui::{Ui, UiError};
use crossterm::style::{Stylize};

pub struct FancyTerminalUi;

impl Ui for FancyTerminalUi {
    fn write_output(&self, msg: &str) {
        use std::io::{stdout, Write};
        let styled = if msg == "You got it!" {
            msg.green()
        } else if msg == "Too small!" || msg == "Too big!" || msg == "Please type a valid number!" || msg == "Enter a number between 1 and 100." {
            msg.red()
        } else {
            msg.grey()
        };
        writeln!(stdout(), "{}", styled).unwrap();
    }
    fn get_guess(&self) -> Result<u32, UiError> {
        let mut s = String::new();
        match std::io::stdin().read_line(&mut s) {
            Ok(0) => Err(UiError::Quit), // EOF
            Ok(_) => match s.trim().parse::<u32>() {
                Ok(num) => Ok(num),
                Err(_) => {
                    self.write_output("Please type a valid number!");
                    Err(UiError::Parse)
                },
            },
            Err(_) => Err(UiError::Io),
        }
    }
}
