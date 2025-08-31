//! A tiny "Guess the Number" game using egui/eframe.
//!
//! Run with: `cargo run`
//!
//! Notes:
//! - No extra native dependencies required on macOS.
//! - Uses eframe's wgpu backend (Metal on macOS).

use eframe::{egui, App};
use crate::game::{Game as Engine, GameState};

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


struct Game {
    guess: String,
    message: String,
    engine: Engine,
}

impl Game {
    fn new() -> Self {
        Self {
            guess: String::new(),
            message: String::new(),
            engine: Engine::new(),
        }
    }

    fn reset_secret(&mut self) {
        self.engine = Engine::new();
        self.message.clear();
        self.guess.clear();
    }

    fn reveal(&self) -> u32 {
        // Access the secret number for cheat/reveal
        // This requires making secret_number pub or adding a getter in game.rs if you want to avoid pub
        // For now, let's assume you want to add a getter: pub fn secret(&self) -> u32 { self.secret_number }
        self.engine.secret()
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
                    match self.guess.trim().parse::<u32>() {
                        Ok(n) => match self.engine.guess(n) {
                            GameState::Correct => {
                                self.message = format!("🎉 You got it in {} attempts!", self.engine.guesses());
                            }
                            GameState::TooSmall => {
                                self.message = "Too low. Try a higher number.".to_owned();
                            }
                            GameState::TooBig => {
                                self.message = "Too high. Try a lower number.".to_owned();
                            }
                            GameState::Invalid => {
                                self.message = "Enter a number between 1 and 100.".to_owned();
                            }
                            _ => {}
                        },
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
                    self.message = format!("(Cheat) Secret is {}", self.reveal());
                }
                ui.label(format!("Attempts: {}", self.engine.guesses()));
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.small("Made with egui/eframe");
            });
        });
    }
}
