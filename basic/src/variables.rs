pub fn variables_examples() {
    println!("=== VARIABLES AND MUTABILITY IN RUST ===\n");

    // 1. IMMUTABLE VARIABLES (DEFAULT)

    println!("--- 1. Immutable Variables (Default) ---");
    let x = 5; // Immutable by default
    println!("Immutable x = {}", x);
    // x = 6;  // ERROR: cannot assign twice to immutable variable

    let name = "Alice"; // Immutable string slice
    println!("Immutable name = {}", name);

    // 2. MUTABLE VARIABLES (mut keyword)

    println!("\n--- 2. Mutable Variables ---");
    let mut y = 5; // Mutable variable
    println!("Initial y = {}", y);
    y = 6; // Allowed: y is mutable
    println!("After mutation y = {}", y);
    y = 10; // Another mutation
    println!("After another mutation y = {}", y);

    let mut count = 0;
    count += 1; // Incrementing mutable variable
    println!("count after increment = {}", count);

    // 3. CONSTANTS (const keyword)

    println!("\n--- 3. Constants ---");
    const MAX_POINTS: u32 = 100_000; // Constant variable
    const PI: f64 = 3.14159; // Another constant
    println!("Constant MAX_POINTS = {}", MAX_POINTS);
    println!("Constant PI = {}", PI);
    // Constants must have explicit type annotation
    // Constants are evaluated at compile time
    // Cannot be mutable: const mut x = 5;  // ERROR

    // 4. SHADOWING

    println!("\n--- 4. Shadowing (Redefining Variables) ---");
    let z = 5; // Initial immutable variable
    println!("Original z = {}", z);

    let z = z + 1; // Shadowing: new z
    println!("Shadowed z (z + 1) = {}", z);

    let z = z * 2; // Shadowing again: new z
    println!("Shadowed z (z * 2) = {}", z);

    // Shadowing with different type
    let spaces = "   "; // spaces is a &str
    println!("spaces (string) = '{}'", spaces);
    let spaces = spaces.len(); // spaces is now usize
    println!("spaces (number) = {}", spaces);

    // Shadowing vs mutation difference
    let mut mutable_var = 5; // mutable variable
    mutable_var = mutable_var + 1; // mutate the same variable
    println!("Mutated variable = {}", mutable_var);
    // With mutation, type must stay the same
    // mutable_var = "string";  // ERROR: type mismatch

    // 5. IMMUTABLE BINDING WITH PATTERNS

    println!("\n--- 5. Destructuring / Pattern Binding ---");
    let (a, b, c) = (1, 2, 3); // Tuple destructuring
    println!("Tuple unpacking: a={}, b={}, c={}", a, b, c);

    let (x, y) = (10, 20); // Another tuple destructuring
    println!("x={}, y={}", x, y);

    // 6. SCOPE

    println!("\n--- 6. Variable Scope ---");
    let outer = "outer scope"; // outer variable
    println!("outer = {}", outer);

    {
        let inner = "inner scope"; // inner variable
        println!("inner = {}", inner);
        println!("Can access outer from inner: {}", outer);
    }
    // println!("inner = {}", inner);  // ERROR: inner is out of scope

    // 7. OWNERSHIP AND BORROWING (INTRO)

    println!("\n--- 7. Ownership Basics ---");
    let s1 = String::from("hello"); // s1 owns the String
    let s2 = s1; // ownership moved to s2
    // println!("s1 = {}", s1);  // ERROR: s1 was moved to s2
    println!("s2 = {}", s2);

    // 8. BORROWING

    println!("\n--- 8. Borrowing (References) ---");
    let s3 = String::from("world"); // s3 owns the String
    let s3_ref = &s3; // borrow s3
    println!("s3 = {}", s3);
    println!("s3_ref = {}", s3_ref);
    println!("Both can exist together!");

    // 9. MUTABLE BORROWING

    println!("\n--- 9. Mutable References (Mutable Borrowing) ---");
    let mut s4 = String::from("hello"); // mutable String
    {
        let s4_ref = &mut s4; // mutable borrow
        s4_ref.push_str(", world");
        println!("Inside mutable borrow: s4_ref = {}", s4_ref);
    } // s4_ref goes out of scope here, so we can use s4 again
    modify_string(&mut s4); // mutable borrow in function
    println!("After mutable borrow: s4 = {}", s4);

    // 10. STATIC VARIABLES (static keyword)

    println!("\n--- 10. Static Variables ---");
    static PROGRAM_VERSION: &str = "1.0.0"; // Static variable
    println!("Static PROGRAM_VERSION = {}", PROGRAM_VERSION);

    // Mutable static (unsafe)
    /*
    unsafe {
        static mut COUNTER: u32 = 0; // Mutable static variable
        COUNTER += 1;
        println!("Unsafe mutable static COUNTER = {}", COUNTER);
    }
    */

    // 11. TYPE ANNOTATIONS

    println!("\n--- 11. Type Annotations ---");
    let explicit: i32 = 42; // explicit type annotation
    println!("Explicit type annotation: {}", explicit);

    let inferred = 42; // type inferred as i32
    println!("Type inference: {}", inferred);

    let float_explicit: f64 = 3.14; // explicit float type
    println!("Float explicit: {}", float_explicit);

    // 12. SCALAR TYPES

    println!("\n--- 12. Scalar Types ---");

    // Integers (unsigned)
    let u_byte: u8 = 255; // max value for u8
    let u_short: u16 = 65535; // max value for u16
    let u_int: u32 = 4_294_967_295; // max value for u32
    let u_long: u64 = 18_446_744_073_709_551_615; // max value for u64
    let u_128: u128 = 340_282_366_920_938_463_463_374_607_431_768_211_455; // max value for u128
    println!(
        "Unsigned: u8={}, u16={}, u32={}, u64={}, u128={}",
        u_byte, u_short, u_int, u_long, u_128
    );

    // Integers (signed)
    let i_byte: i8 = -128; // min value for i8
    let i_short: i16 = -32768; // min value for i16
    let i_int: i32 = -2_147_483_648; // min value for i32
    let i_long: i64 = -9_223_372_036_854_775_808; // min value for i64
    println!(
        "Signed: i8={}, i16={}, i32={}, i64={}",
        i_byte, i_short, i_int, i_long
    );

    // Architecture dependent
    let isize_var: isize = -1000; // signed size
    let usize_var: usize = 1000; // unsigned size
    println!(
        "Architecture dependent: isize={}, usize={}",
        isize_var, usize_var
    );

    // Floating point
    let float_32: f32 = 3.14;
    let float_64: f64 = 2.71828;
    println!("Floats: f32={}, f64={}", float_32, float_64);

    // Boolean
    let is_true: bool = true;
    let is_false: bool = false;
    println!("Booleans: true={}, false={}", is_true, is_false);

    // Character
    let char_var: char = 'A';
    let emoji: char = '😊';
    println!("Characters: char={}, emoji={}", char_var, emoji);

    // 13. COMPOUND TYPES: TUPLES

    println!("\n--- 13. Compound Types: Tuples ---");
    let tup: (i32, f64, char) = (500, 6.4, 'a');
    println!("Tuple: {:?}", tup);
    println!("First element: {}", tup.0);
    println!("Second element: {}", tup.1);
    println!("Third element: {}", tup.2);

    let (x, y, z) = tup;
    println!("Destructured: x={}, y={}, z={}", x, y, z);

    // 14. COMPOUND TYPES: ARRAYS

    println!("\n--- 14. Compound Types: Arrays ---");
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {:?}", arr);
    println!("First element: {}", arr[0]);
    println!("Length: {}", arr.len());

    let arr2 = [3; 5]; // Create array with 5 elements all set to 3
    println!("Array with same values: {:?}", arr2);

    // 15. COMPOUND TYPES: VECTORS (Dynamic Arrays)

    println!("\n--- 15. Vectors (Dynamic Arrays) ---");
    let mut vec: Vec<i32> = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(3);
    println!("Vector: {:?}", vec);

    let vec2 = vec![1, 2, 3, 4, 5];
    println!("Vector macro: {:?}", vec2);

    // 16. STRINGS

    println!("\n--- 16. String Types ---");
    let string_literal: &str = "hello";
    println!("String literal (&str): {}", string_literal);

    let string_owned: String = String::from("world");
    println!("Owned String: {}", string_owned);

    let string_from_literal = "test".to_string();
    println!("String from literal: {}", string_from_literal);

    // 17. VARIABLE LIFETIME

    println!("\n--- 17. Variable Lifetime ---");
    {
        let temp = "temporary";
        println!("Inside block: {}", temp);
    }
    // temp is no longer available here

    println!("\n=== END OF EXAMPLES ===");
}

// Helper function to modify a mutable reference
fn modify_string(s: &mut String) {
    s.push_str(" modified");
}
