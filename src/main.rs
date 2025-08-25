
use std::cmp::Ordering;
mod terminal;

use rand::Rng;

fn main() {
    terminal::write_output("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        terminal::write_output("Please input your guess.");

        let guess = match terminal::get_guess() {
            Ok(n) => n,
            Err(terminal::TerminalError::Parse) => {
                continue;
            }
            Err(_) => {
                terminal::write_output("\nEOF or input error. Exiting.");
                break;
            }
        };

        if !(1..=100).contains(&guess) {
            terminal::write_output("Enter a number between 1 and 100.");
            continue;
        }

        match guess.cmp(&secret_number) {
            Ordering::Less => terminal::write_output("Too small!"),
            Ordering::Greater => terminal::write_output("Too big!"),
            Ordering::Equal => {
                terminal::write_output("You got it!");
                break;
            },
        }
    }
}