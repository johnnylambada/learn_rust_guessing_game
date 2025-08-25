
#[derive(Debug)]
pub enum TerminalError {
    Io,
    Parse,
    Quit,
}

pub fn get_guess() -> Result<u32, TerminalError> {
    let mut s = String::new();
    match std::io::stdin().read_line(&mut s) {
        Ok(0) => Err(TerminalError::Quit), // EOF
        Ok(_) => match s.trim().parse::<u32>() {
            Ok(num) => Ok(num),
            Err(_) => {
                write_output("Please type a valid number!");
                Err(TerminalError::Parse)
            },
        },
        Err(_) => Err(TerminalError::Io),
    }
}

pub fn write_output(msg: &str) {
    println!("{}", msg);
}
