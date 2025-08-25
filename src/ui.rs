pub trait Ui {
    fn info(&self, msg: &str);
    fn error(&self, msg: &str);
    fn success(&self, msg: &str);
    fn get_guess(&self) -> Result<u32, UiError>;
}

#[derive(Debug)]
pub enum UiError {
    Io,
    Parse,
    Quit,
}

