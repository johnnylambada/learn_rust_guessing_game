pub trait GameUI {
    fn start() -> Result<(), Box<dyn std::error::Error>>;
}
