use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    let mut is_done = false;

    println!("Guess the number!");
    while !is_done {
        let mut rng = rand::rng();
        let secret_number = rng.random_range(1..=100);
        println!("Please enter a number: ");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                is_done = true;
                return;
            }
        }
    }
}
