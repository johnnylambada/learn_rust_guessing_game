pub trait Ui {
    fn write_output(&self, msg: &str);
    fn get_guess(&self) -> Result<u32, UiError>;
}

#[derive(Debug)]
pub enum UiError {
    Io,
    Parse,
    Quit,
}

pub struct TerminalUi;

impl Ui for TerminalUi {
    fn write_output(&self, msg: &str) {
        println!("{}", msg);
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
