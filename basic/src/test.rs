pub fn basic_ownership_examples_0() {
    let x: u8 = 5; // x is an integer stored on the stack
    process_integer(x); // x is copied to the function, ownership is not moved
    println!("After process_integer, x is still accessible: {}", x); // x is still accessible here
}
fn process_integer(num: u8) {
    println!("Inside process_integer, num: {}", num);
}
pub fn basic_ownership_examples_1() {
    let x: String = String::from("Hello"); // x is a String stored on the heap
    process_string(x); // ownership of x is moved to the function
    // println!("After process_string, x is still accessible: {}", x); // x is not accessible here, this will cause a compile-time error
}
fn process_string(s: String) {
    println!("Inside process_string, s: {}", s); // Trying to use s after this function will cause a compile-time error
}
pub fn ownership_tests_0() {
    basic_ownership_examples_0();
    basic_ownership_examples_1();
}

pub fn ownership_tests_1() {
    let s1: String = get_string(); // ownership of the returned String is moved to s1
    println!("String from function: s1:{}", s1);

    let s2: String = String::from("world"); // s2 owns this String world (heap allocated)
    let s3: String = send_get_string(s2); // ownership of s2 is moved to the function and then returned to s3

    println!(
        "This is s3 after ownership moved in and out of function: {}",
        s3
    );
}

fn get_string() -> String {
    let new_string: String = String::from("hello"); // new_string owns this String hello
    return new_string; // ownership of new_string is moved to the caller
}
fn send_get_string(received_string: String) -> String {
    return received_string; // ownership of received_string is moved back to the caller  
}

pub fn ownership_tests_2() {
    let s1: String = String::from("hello"); // s1 owns this String hello
    let (s2, len) = calculate_length(s1); // ownership of s1 is moved to the function and then returned to s2  
    println!("The length of '{}' is {}.", s2, len);
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() returns the length of the String
    return (s, length); // ownership of s is moved back to the caller along with length
}

/*
BORROWING OPERATIONS
    This is done using references. A reference is a pointer to a value that does not own the value it points to.
    References are immutable by default, meaning you cannot modify the value they point to.
    To create a reference, use the & symbol before a variable name.
    When you pass a reference to a function, you are borrowing the value, not taking ownership of it.
    This allows you to use the value without transferring ownership, which is useful for preventing unnecessary copies and maintaining data integrity.
*/
pub fn borrowing_oprations() {
    let s1: String = String::from("Hello");
    let len: usize = calculate_lengths(&s1); // we are passing the reference of s1 to the function this is a borrowing operation
    println!("The length of '{}' is {}.", s1, len);
}
fn calculate_lengths(s: &String) -> usize {
    return s.len(); // we can use s here but we cannot modify it
}

/*
Note: You can have either one mutable reference or any number of immutable references to a value at a time, but not both. This prevents data races.
Also, references must always be valid. Rust's borrow checker ensures that references do not outlive the data they point to.
*/

pub fn mutable_borrowing_operations() {
    let mut s1: String = String::from("Hello");
    change_string(&mut s1); // we are passing the mutable reference of s1 to the function this is a mutable borrowing operation
    println!("Modified string: {}", s1);
}
fn change_string(s: &mut String) {
    s.push_str(", world"); // we can modify s here because it is a mutable reference
}

/*
Note: In Case of Multiple Mutable References
You cannot have multiple mutable references to the same value at the same time. This is to prevent data races. However, you can create multiple mutable references in different scopes.
if you need to have multiple mutable references, you can use scopes to limit the lifetime of each reference.

*/
pub fn multiple_mutable_references() {
    let mut s: String = String::from("Hello");

    {
        let r1: &mut String = &mut s; // first mutable reference
        r1.push_str(", world");
        println!("First mutable reference: {}", r1);
    } // r1 goes out of scope here, so we can create a new mutable reference

    let r2: &mut String = &mut s; // second mutable reference
    r2.push_str("!");
    println!("Second mutable reference: {}", r2);
}
