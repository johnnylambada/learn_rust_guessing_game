use std::cmp::Ordering;
use std::io::{BufRead};

use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut lines = std::io::stdin().lock().lines();

    loop {
        println!("Please input your guess.");

        let line = match lines.next() {
            None => { eprintln!("\nEOF. Exiting."); break; }
            Some(Err(e)) => { eprintln!("Read error: {e}"); continue; }
            Some(Ok(s)) => s,
        };

        let guess = line
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=100).contains(n));

        let guess = match guess {
            Some(n) => n,
            None => { println!("Please enter a number between 1 and 100."); continue; }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You got it!");
                break;
            },
        }
    }
}