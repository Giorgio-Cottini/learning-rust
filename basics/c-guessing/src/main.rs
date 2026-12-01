use std::io; //import input/output library -> its like "using namespace std"
use std::cmp::Ordering; //to do comparisons
use rand::prelude::*; //import random number generator library

fn main() {
    // define immutable variable
    let fingers = rand::rng().random_range(1..=5); //random number between 1 and 5
    println!("How many fingers am I holding?");
    loop{
        // define mutable (mut) variable
        let mut guess = String::new();
        //user input
        io::stdin() 
            .read_line(&mut guess) //"borrowing": mutable reference to "guess"
            .expect("How did you break this?"); //error handling

        //proper parsing -> if the user inputs a non-number, the user can retry
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("That's not a number!");
                continue;
            }
        };
        //conditional statement -> this breaks the loop
        if guess > 5 {
            println!("Oh come on! {guess} fingers? Gotta be less than 6. I'm tired of this, goodbye.");
            return; //exit program
        }

        // this is literally an if/else statement but a tiny bit cooler. Compiles to the same actions though.
        match guess.cmp(&fingers) {
            Ordering::Less => println!("Nope, more."),
            Ordering::Greater => println!("Nope, less."),
            Ordering::Equal => {
                println!("OH MY GOD HOW DID YOU KNOW THAT?!");
                break; //breaks the loop
            }
        }
    }
}
