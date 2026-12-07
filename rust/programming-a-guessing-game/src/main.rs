// This file is improved from the original code provided in the Rust programming language tutorial. It serves as a starting point for building a simple guessing game. The program will be expanded to include functionality for generating a random number, accepting user input, and providing feedback on the user's guesses.

/*
This is a simple guessing game implemented in Rust. The program generates a random number and prompts the user to guess it. It provides feedback on whether the guess is too high, too low, or correct. The game continues until the user guesses the correct number.
The 'use' statement imports the necessary modules from the standard library, specifically for input/output operations. The 'main' function serves as the entry point of the program, where the game logic will be implemented.
The 'std' module provides essential functionalities for handling input and output, while the 'io' module allows for reading user input and writing output to the console. 
The '::' operator is used to access items within a module, allowing for organized and modular code structure. 
The 'self' keyword is used to refer to the current module, enabling access to its items. The 'Write' trait is imported to facilitate writing output to the console.
*/
use std::io::{self, Write};

/*
The 'rand' crate is imported to provide functionality for generating random numbers. 
The 'prelude' module is used to bring commonly used items into scope, allowing for easier access to random number generation functions.
*/
use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    // The 'print!' macro is used to print a message to the console without a newline.
    print!("Please input your guess: ");

    /*
    The 'let;' statement is used to declare a mutable variable 'guess' of type 'String'. 
    The 'mut' keyword allows the variable to be modified later in the program.
    The 'String::new()' function initializes an empty string. 
    */
    let mut guess = String::new();

    /*
    The 'io::stdout()' function is used to access the standard output stream, allowing the program to write output to the console.
    The '.flush()' method is used to flush the standard output buffer, ensuring that any pending output is written to the console immediately.
    The '.expect()' method is used to handle any potential errors that may occur during the flushing process.
    */
    io::stdout()
        .flush()
        .expect("Failed to flush stdout");

    /*
    The 'io::stdin()' function is used to access the standard input stream, allowing the program to read user input from the console.
    The '.read_line()' function reads a line of input from the standard input and appends it to the provided string, including the newline character.
    The '.expect()' method is used to handle any potential errors that may occur during the reading process.
    The '&' symbol is used to pass a mutable reference to the 'guess' variable, allowing the function to modify its value directly.
    */
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    /* 
    The 'rand::rng()' function is used to create a random number generator.
    The '.random_range()' method generates a random number within the specified range (1 to 100, inclusive).
    */
    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {}", secret_number);

    println!("You guessed: {guess}");
}
