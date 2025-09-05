use leptos::{component, IntoView, create_rw_signal, view, event_target_value, SignalGet, SignalSet, SignalUpdate, ev::MouseEvent};
use wasm_bindgen::prelude::*;
use common::game::{Game, GameState};

#[component]
pub fn GuessingGame() -> impl IntoView {
    // State for the game
    let game = create_rw_signal(Game::new());
    let guess = create_rw_signal(String::new());
    let message = create_rw_signal(String::new());
    let attempts = create_rw_signal(0);

    let on_guess = {
        let game = game.clone();
        let guess = guess.clone();
        let message = message.clone();
        let attempts = attempts.clone();
        move || {
            let guess_val = guess.get().trim().parse::<u32>();
            match guess_val {
                Ok(n) => {
                    let mut result = GameState::Invalid;
                    game.update(|g| {
                        result = g.guess(n);
                    });
                    match result {
                        GameState::Correct => {
                            message.set(format!("🎉 You got it in {} attempts!", game.get().guesses()));
                            attempts.set(game.get().guesses());
                        }
                        GameState::TooSmall => message.set("Too low. Try a higher number.".to_owned()),
                        GameState::TooBig => message.set("Too high. Try a lower number.".to_owned()),
                        GameState::Invalid => message.set("Enter a number between 1 and 100.".to_owned()),
                        _ => {}
                    }
                }
                Err(_) => message.set("Please type a valid number.".to_owned()),
            }
        }
    };

    let on_new = {
        let game = game.clone();
        let message = message.clone();
        let guess = guess.clone();
        let attempts = attempts.clone();
        move |_| {
            game.set(Game::new());
            message.set("Picked a new number!".to_owned());
            guess.set(String::new());
            attempts.set(0);
        }
    };

    let on_reveal = {
        let game = game.clone();
        let message = message.clone();
        move |_| {
            message.set(format!("(Cheat) Secret is {}", game.get().secret()));
        }
    };

    view! { cx,
        <main>
            <h1>"Guess the Number"</h1>
            <p>"I picked a number between 1 and 100. Type your guess and press Enter or click Guess."</p>
            <input
                type="text"
                prop:value=guess
                on:input=move |ev| guess.set(event_target_value(&ev))
                on:keydown=move |ev| {
                    if ev.key() == "Enter" { on_guess() }
                }
            />
            <button on:click=move |_: MouseEvent| on_guess()>"Guess"</button>
            <p>{message}</p>
            <button on:click=on_new>"New Number"</button>
            <button on:click=on_reveal>"Reveal"</button>
            <span>{format!("Attempts: {}", attempts.get())}</span>
        </main>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    leptos::mount_to_body(|| view! { <GuessingGame /> })
}
