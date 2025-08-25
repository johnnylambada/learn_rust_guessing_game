use std::cmp::Ordering;
use std::io::{BufRead};

use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut lines = std::io::stdin().lock().lines();


    loop {
        println!("Please input your guess.");

        let guess = match lines
            .next()
            .and_then(|res| res.ok())
            .and_then(|input| input.trim().parse::<u32>().ok()
            .filter(|n| (1..=100).contains(n))
        ) {
            Some(num) => num,
            None => {
                println!("Error: Please type a valid number!");
                continue;
            }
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