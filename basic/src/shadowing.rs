/**
 * Shadowing in Rust allows you to declare a new variable with the same name as a previous variable.
 * The new variable shadows the previous one, meaning that the previous variable is no longer accessible.
 * This is useful for transforming data while keeping the same variable name.
 */

pub fn shadowing_examples() {
    let x = 5; // Initial declaration of x
    println!("Initial x: {}", x); // Print the initial value of x
    let x = x + 10; // Shadowing x with a new value
    println!("Shadowed x: {}", x); // Print the shadowed value of x
    {
        let x = x * 2; // Shadowing x again in a new scope
        println!("Shadowed x in inner scope: {}", x); // Print the inner scope shadowed value of x
    }
    println!("x after inner scope: {}", x); // Print the value of x after the inner scope
    let spaces = "   "; // Initial declaration of spaces
    println!("Initial spaces: '{}'", spaces); // Print the initial value of spaces
    let spaces = spaces.len(); // Shadowing spaces with its length
    println!("Length of spaces: {}", spaces); // Print the length of spaces
}
