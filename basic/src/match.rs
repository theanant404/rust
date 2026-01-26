/**
 * Match Expressions in Rust
 *  This module demonstrates the use of match expressions in Rust.
 * It includes examples of matching on different data types and patterns.
 *
 */
// Example of using match expressions in Rust
pub fn match_examples() {
    let number = 7;

    // Match expression with integer
    match number {
        1 => println!("One"),
        2 | 3 | 5 | 7 | 11 => println!("This is a prime number"),
        13..=19 => println!("A teen number"),
        _ => println!("A number"),
    }

    let character = 'a';

    // Match expression with character
    match character {
        'a'..='z' => println!("Lowercase letter"),
        'A'..='Z' => println!("Uppercase letter"),
        _ => println!("Not a letter"),
    }

    let boolean = true;

    // Match expression with boolean
    match boolean {
        true => println!("It's true!"),
        false => println!("It's false!"),
    }
}
