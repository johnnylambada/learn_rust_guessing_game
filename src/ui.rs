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

