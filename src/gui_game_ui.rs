use eframe::Result;

pub trait GameUI {
    fn start() -> Result<()>;
}
