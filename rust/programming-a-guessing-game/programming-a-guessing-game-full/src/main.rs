/*
The 'cmp' module is imported to provide functionality for comparing values.
The 'Ordering' enum is used to represent the result of a comparison, indicating whether one value is less than, greater than, or equal to another value.
*/ 
use std::cmp::Ordering;

use std::io::{self, Write};
use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        print!("Please input your guess: ");

        let mut guess = String::new();

        io::stdout()
            .flush()
            .expect("Failed to flush stdout");

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        /*
        The 'u32' type is used to represent an unsigned 32-bit integer, which is suitable for storing the user's guess.
        The 'trim()' method is called on the 'guess' string to remove any leading or trailing whitespace, including the newline character.
        The 'parse()' method attempts to convert the trimmed string into a 'u32' value. 
        The 'match' statement is used to handle the result of the parsing operation.
        The 'Ok(num)' arm is executed if parsing is successful, and the parsed number is assigned to the 'guess' variable.
        The 'Err(_) arm is executed if parsing fails, and the program continues to the next iteration of the loop, prompting the user to input a valid number.
        The 'continue' statement is used to skip the rest of the loop body and start the next iteration, allowing the user to input a new guess without terminating the program.
        This approach ensures that the program can handle invalid input gracefully, prompting the user to enter a valid number without crashing or exiting unexpectedly.
        */ 
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        /*
        The 'match' statement is used to compare the user's guess with the secret number.
        The '.cmp()' method is called on the 'guess' variable, passing a reference to the 'secret_number' as an argument.
        The result of the comparison is an 'Ordering' value, which can be 'Less', 'Greater', or 'Equal'.
        The 'Ordering::Less' arm is executed if the guess is less than the secret number, and a message indicating that the guess is too small is printed to the console.
        The 'Ordering::Greater' arm is executed if the guess is greater than the secret number, and a message indicating that the guess is too big is printed to the console.
        The 'Ordering::Equal' arm is executed if the guess is equal to the secret number, and a message indicating that the user has won is printed to the console. The 'break' statement is used to exit the loop, ending the game.
        The 'break' statement is used to exit the loop, ending the game when the user guesses the correct number.
        This approach provides clear feedback to the user based on their input, guiding them towards the correct answer while maintaining a simple and interactive game flow 
        */ 
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}