//! A tiny "Guess the Number" game using egui/eframe.
//!
//! Run with: `cargo run`
//!
//! Notes:
//! - No extra native dependencies required on macOS.
//! - Uses eframe's wgpu backend (Metal on macOS).

use eframe::{egui, App};
use rand::Rng;

pub fn run_gui() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 260.0])
            .with_min_inner_size([380.0, 220.0])
            .with_title("Guess the Number (egui)"),
        ..Default::default()
    };

    eframe::run_native(
        "Guess the Number (egui)",
        options,
        Box::new(|_cc| Box::new(Game::new())),
    )
}

#[derive(Default)]
struct Game {
    /// Text field where the user types the guess.
    guess: String,
    /// Message shown under the input (tips / win/lose feedback).
    message: String,
    /// Secret number in [1, 100].
    secret: u32,
    /// Number of attempts in the current round.
    attempts: u32,
}

impl Game {
    fn new() -> Self {
        let mut g = Self::default();
        g.reset_secret();
        g
    }

    fn reset_secret(&mut self) {
        self.secret = rand::thread_rng().gen_range(1..=100);
        self.attempts = 0;
        self.message.clear();
        self.guess.clear();
    }
}

impl App for Game {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Guess the Number");
            ui.separator();

            ui.label("I picked a number between 1 and 100.\nType your guess and press Enter or click Guess.");

            // Input + Guess button in one row
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let input = egui::TextEdit::singleline(&mut self.guess)
                    .hint_text("1..=100")
                    .desired_width(120.0);
                let resp = ui.add(input);

                // Pressing Enter submits:
                let pressed_enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                // Guess button:
                let clicked_button = ui.button("Guess").clicked();

                if pressed_enter || clicked_button {
                    // Try parse
                    match self.guess.trim().parse::<u32>() {
                        Ok(n) if (1..=100).contains(&n) => {
                            self.attempts += 1;
                            if n == self.secret {
                                self.message = format!("🎉 You got it in {attempts} attempts!", attempts=self.attempts);
                            } else if n < self.secret {
                                self.message = "Too low. Try a higher number.".to_owned();
                            } else {
                                self.message = "Too high. Try a lower number.".to_owned();
                            }
                        }
                        Ok(_) => {
                            self.message = "Enter a number between 1 and 100.".to_owned();
                        }
                        Err(_) => {
                            self.message = "Please type a valid number.".to_owned();
                        }
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(&self.message);

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("New Number").clicked() {
                    self.reset_secret();
                    self.message = "Picked a new number!".to_owned();
                }
                if ui.button("Reveal").clicked() {
                    self.message = format!("(Cheat) Secret is {}", self.secret);
                }
                ui.label(format!("Attempts: {}", self.attempts));
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.small("Made with egui/eframe");
            });
        });
    }
}
