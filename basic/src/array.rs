/**
 * Array in Rust
 *  An array is a collection of elements of the same type, stored in contiguous memory locations.
 *  Arrays have a fixed size, which means that once they are created, their size cannot be changed.
 *  Arrays are useful when you know the number of elements in advance and want to store them in a single variable.
 *  Syntax:
 *  let array_name: [data_type; size] = [element1, element2, element3, ...];
 *  Example:
 *  let numbers: [i32; 5] = [1, 2, 3, 4, 5];
 *  Accessing elements:
 *  You can access elements of an array using their index, which starts from 0.
 *  Example:
 *  let first_element = numbers[0]; // Access the first element
 *  let second_element = numbers[1]; // Access the second element
 *  Iterating over an array:
 *  You can use a for loop to iterate over the elements of an array.
 *  Example:
 *  for number in numbers.iter() {
 *      println!("{}", number);
 *  }
 *  Note: Arrays in Rust have a fixed size, so if you need a collection that can grow or shrink, consider using a vector (Vec<T>) instead.
 *
*/

// example code for array in rust
fn array_examples() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Declare an array of integers and max size 5 and max size of each element is 4 bytes
    println!("First element: {}", numbers[0]); // Access and print the first element
    println!("Second element: {}", numbers[1]); // Access and print the second element
    println!("Array: {:?}", numbers); // Print the entire array
}
// array Methods in rust
fn array_methods_examples() {
    let mut numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Declare a mutable array of integers
    println!("Original Array: {:?}", numbers); // Print the original array  
    numbers[0] = 10; // Modify the first element of the array
    println!("Modified Array: {:?}", numbers); // Print the modified array
    let length = numbers.len(); // Get the length of the array
    println!("Length of Array: {}", length); // Print the length of the array
    for number in numbers.iter() {
        // Iterate over the elements of the array
        println!("Element: {}", number); // Print each element
    }
}

// Array Slicing in Rust
fn array_slicing_examples() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Declare an array of integers
    let slice: &[i32] = &numbers[1..4]; // Create a slice of the array from index 1 to 3
    println!("Array Slice: {:?}", slice); // Print the array slice
    for number in slice.iter() {
        // Iterate over the elements of the slice
        println!("Slice Element: {}", number); // Print each element of the slice
    }
}

// Array Initialization with Default Values in Rust
fn array_initialization_examples() {
    let numbers: [i32; 5] = [0; 5]; // Declare an array of integers with default value 0
    println!("Initialized Array: {:?}", numbers); // Print the initialized array
    for number in numbers.iter() {
        // Iterate over the elements of the array
        println!("Element: {}", number); // Print each element
    }
}

// Array Passing Functions in Rust
fn array_passing_examples() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Declare an array of integers
    print_array(&numbers); // Pass a reference to the array to the function
}
fn print_array(arr: &[i32; 5]) {
    // Function to print the elements of the array
    for number in arr.iter() {
        println!("Array Element: {}", number); // Print each element
    }
}

fn array_passing_example_by_reference() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Declare an array of integers
    modify_array(&numbers); // Pass a reference to the array to the function
    println!("Array after function call: {:?}", numbers); // Print the array after function call
}
fn modify_array(arr: &[i32; 5]) {
    // Function to attempt to modify the elements of the array
    // arr[0] = 10; // This line would cause a compile-time error
    for number in arr.iter() {
        println!("Array Element: {}", number); // Print each element
    }
}

pub fn array_module_examples() {
    array_examples();
    array_methods_examples();
    array_slicing_examples();
    array_initialization_examples();
    array_passing_examples();
    array_passing_example_by_reference();
}
