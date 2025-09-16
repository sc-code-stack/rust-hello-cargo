use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the Number!");
    
    let secret_number = rand::thread_rng().gen_range(1..=100);
    
    loop{
        println!("Please input your guess.");
        
        let mut guess = String::new(); //Creates a mutable variable for the user input
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Input a number!");
                continue;
            }
        };
            
        println!("You guessed: {guess}");
        
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too large!"),
            Ordering::Equal => {
                println!("You Win! The number was {secret_number}");
                break;
            }
        }
    }
}
