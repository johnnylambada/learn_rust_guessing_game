use rand::Rng;

#[derive(Debug, PartialEq, Clone)]
pub enum GameState {
    TooSmall,
    TooBig,
    Correct,
    Invalid,
    Quit,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Game {
    secret_number: u32,
    guesses: i32,
}

impl Game {
    pub fn new() -> Self {
        let secret_number = rand::thread_rng().gen_range(1..=100);
        Game {
            secret_number,
            guesses: 0,
        }
    }

    pub fn guess(&mut self, guess: u32) -> GameState {
        self.guesses += 1;
        if !(1..=100).contains(&guess) {
            return GameState::Invalid;
        }
        use std::cmp::Ordering;
        match guess.cmp(&self.secret_number) {
            Ordering::Less => GameState::TooSmall,
            Ordering::Greater => GameState::TooBig,
            Ordering::Equal => GameState::Correct,
        }
    }

    pub fn guesses(&self) -> i32 {
        self.guesses
    }

    pub fn secret(&self) -> u32 {
        self.secret_number
    }

    pub fn new_with_secret(secret_number: u32) -> Self {
        Game {
            secret_number,
            guesses: 0,
        }
    }
}
