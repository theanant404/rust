/**
 * Vactors in Rust
 *  This module demonstrates the use of vectors (vactors) in Rust.
 * Vectors are dynamic arrays that can grow and shrink in size.
 * Creating a Vector:
 * You can create a vector using the Vec::new() function or the vec! macro.
 * Example:
 * let mut numbers: Vec<i32> = Vec::new(); // Create an empty vector
 * let mut numbers = vec![1, 2, 3, 4, 5]; // Create a vector with initial values
 * Adding Elements:
 * You can add elements to a vector using the push() method.
 * Example:
 * numbers.push(6); // Add an element to the end of the vector
 * Accessing Elements:
 * You can access elements of a vector using indexing or the get() method.
 * Example:
 * let first_element = numbers[0]; // Access the first element
 * let second_element = numbers.get(1); // Access the second element safely
 * Iterating over a Vector:
 * You can use a for loop to iterate over the elements of a vector.
 * Example:
 * for number in &numbers {
 *     println!("{}", number);
 * }
 * Note: Vectors in Rust are heap-allocated and can grow in size, making them more flexible than arrays.
 * However, they may have a performance overhead due to dynamic resizing.
 */

// example code for vactor in rust
fn vactor_examples() {
    let mut numbers: Vec<i32> = Vec::new(); // Create an empty vector
    numbers.push(1); // Add elements to the vector
    numbers.push(2);
    numbers.push(3);
    println!("Vector: {:?}", numbers); // Print the entire vector
    println!("First element: {}", numbers[0]); // Access and print the first element
    println!("Second element: {}", numbers[1]); // Access and print the second element
    for number in &numbers {
        // Iterate over the elements of the vector
        println!("Element: {}", number); // Print each element
    }
}

// vactor Methods in rust
fn vactor_methods_examples() {
    let mut numbers: Vec<i32> = vec![1, 2, 3, 4, 5]; // Create a vector with initial values
    println!("Original Vector: {:?}", numbers); // Print the original vector  
    numbers.push(6); // Add an element to the end of the vector
    println!("Vector after push: {:?}", numbers); // Print the vector after push
    numbers.pop(); // Remove the last element from the vector
    println!("Vector after pop: {:?}", numbers); // Print the vector after pop
    let length = numbers.len(); // Get the length of the vector
    println!("Length of Vector: {}", length); // Print the length of the vector
    for number in &numbers {
        // Iterate over the elements of the vector
        println!("Element: {}", number); // Print each element
    }
}

// Vactor Slicing in Rust
fn vactor_slicing_examples() {
    let numbers: Vec<i32> = vec![1, 2, 3, 4, 5]; // Create a vector with initial values
    let slice: &[i32] = &numbers[1..4]; // Create a slice of the vector from index 1 to 3
    println!("Vector Slice: {:?}", slice); // Print the vector slice
    for number in slice {
        // Iterate over the elements of the slice
        println!("Slice Element: {}", number); // Print each element of the slice
    }
}
// Vactor Initialization with Default Values in Rust
fn vactor_initialization_examples() {
    let numbers: Vec<i32> = vec![0; 5]; // Create a vector with default value 0
    println!("Initialized Vector: {:?}", numbers); // Print the initialized vector
    for number in &numbers {
        // Iterate over the elements of the vector
        println!("Element: {}", number); // Print each element
    }
}
// Vactor Passing Functions in Rust
fn vactor_passing_function_examples() {
    let numbers: Vec<i32> = vec![1, 2, 3, 4, 5]; // Create a vector with initial values
    print_vactor(&numbers); // Pass a reference to the vector to the function
}
fn print_vactor(v: &Vec<i32>) {
    // Function to print the elements of the vector
    for number in v {
        println!("Vector Element: {}", number); // Print each element
    }
}
fn vactor_passing_example_by_reference() {
    let numbers: Vec<i32> = vec![1, 2, 3, 4, 5]; // Create a vector with initial values
    modify_vactor(&numbers); // Pass a reference to the vector to the function
}
fn modify_vactor(v: &Vec<i32>) {
    // Function to attempt to modify the vector (will not compile)
    // v.push(6); // This line would cause a compile-time error because we cannot modify through an immutable reference
    for number in v {
        println!("Vector Element: {}", number); // Print each element
    }
}

pub fn run_vactor_examples() {
    vactor_examples();
    vactor_methods_examples();
    vactor_slicing_examples();
    vactor_initialization_examples();
    vactor_passing_function_examples();
    vactor_passing_example_by_reference();
}
