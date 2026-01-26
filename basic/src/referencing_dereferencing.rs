// This module demonstrates the concepts of referencing and dereferencing in Rust.

// References allow you to refer to some value without taking ownership of it.
// This is useful for avoiding unnecessary copies of data.

pub fn referencing_dereferencing_examples() {
    let s1 = String::from("Hello, Rust!"); // Create a String
    let len = calculate_length(&s1); // Pass a reference to the String

    println!("The length of '{}' is {}.", s1, len); // s1 can still be used here

    // main_dereference(); // Demonstrate dereferencing
    main_mutable_reference(); // Demonstrate mutable references
}

// This function takes a reference to a String and returns its length.
fn calculate_length(s: &String) -> usize {
    s.len() // Return the length of the String
}

// Dereferencing allows you to access the value that a reference points to.
fn main_dereference() {
    let x = 5; // An integer
    let y = &x; // y is a reference to x
    println!("The value of y is {}.", y + 1); // Use y directly (Rust automatically dereferences)
    println!("The value of y is {}.", *y + 1); // Dereference y to get the value of x
    // Another example
}

// Mutable references allow you to change the value of the data being referenced.
fn main_mutable_reference() {
    let mut s = String::from("Hello");
    change(&mut s); // Pass a mutable reference to the String
    println!("Changed string: {}", s);
    // another example
    let mut num = 10;
    {
        let r1 = &mut num; // Create a mutable reference to num
        *r1 += 5; // Modify the value through the mutable reference
    } // r1 goes out of scope here, so we can create another mutable reference
    let r2 = &mut num; // Create another mutable reference to num
    *r2 *= 2; // Modify the value through the new mutable reference
    // r2 *= 3; // this is not dereferencing, just multiplying the reference itself by 3( this is not allowed in rust it will cause error that error called `DerefMut::deref_mut` on a `&mut` reference which is not allowed)
    println!("Final value of num: {}", num); // Print the final value of num
}

fn change(s: &mut String) {
    s.push_str(", world!"); // Modify the String through the mutable reference
}

// Dangling references occur when a reference points to data that has gone out of scope.
// Rust prevents dangling references at compile time.
// The following code would cause a compile-time error if uncommented:

