pub trait GameUI {
    fn start(&self) -> Result<(), Box<dyn std::error::Error>>;
}
