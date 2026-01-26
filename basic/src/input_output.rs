/**
 * Input and Output operations in Rust
 * This module demonstrates basic input and output operations using the standard library.
 *
 */
use std::io;
// Function to read a line from standard input and print it
pub fn input_output_example() {
    let mut input = String::new();
    println!("Please enter some text:");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    println!("You entered: {}", input.trim());
}
