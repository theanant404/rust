// STRUCT DEFINITIONS

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
}

// ALL FUNCTION IMPLEMENTATIONS (OUTSIDE MAIN)

// 1. Basic function
fn say_hello() {
    println!("Hello!");
}

// 2. Function with parameters
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add_numbers(a: i32, b: i32) {
    println!("{} + {} = {}", a, b, a + b);
}

// 3. Multiple parameters
fn describe_person(name: &str, age: u32, is_student: bool) {
    println!("{} is {} years old. Student: {}", name, age, is_student);
}

// 4. Return value
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

// 5. Implicit return (no semicolon)
fn get_number() -> i32 {
    42
}

fn compute_square(x: i32) -> i32 {
    x * x
}

// 6. Return tuple
fn get_tuple() -> (i32, String, f64) {
    (42, String::from("hello"), 3.14)
}

fn find_min_max(numbers: Vec<i32>) -> (i32, i32) {
    let mut min = numbers[0];
    let mut max = numbers[0];
    for &num in &numbers {
        if num < min {
            min = num;
        }
        if num > max {
            max = num;
        }
    }
    (min, max)
}

// 7. Return struct
fn create_person(name: &str, age: u32) -> Person {
    Person {
        name: String::from(name),
        age,
    }
}

// 8. Return Option
fn find_user(name: &str) -> Option<String> {
    match name {
        "Alice" | "Bob" | "Charlie" => Some(String::from(name)),
        _ => None,
    }
}

// 9. Return Result
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

// 10. Recursive function
fn factorial(n: u32) -> u32 {
    if n == 0 || n == 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn fibonacci(n: u32) -> u32 {
    if n <= 1 {
        n
    } else {
        fibonacci(n - 1) + fibonacci(n - 2)
    }
}

// 11. Mutable parameters
fn sort_vector(vec: &mut Vec<i32>) {
    vec.sort();
}

// 12. References
fn print_string_length(s: &String) {
    println!("String length: {}", s.len());
}

fn print_value(v: &i32) {
    println!("Value: {}", v);
}

// 13. Mutable references
fn modify_string(s: &mut String) {
    s.push_str(" world");
}

// 14. Taking ownership
fn take_ownership(s: String) {
    println!("Took ownership: {}", s);
}

fn take_ownership_vec(v: Vec<i32>) {
    println!("Took ownership of vec: {:?}", v);
}

// 15. Generic functions
fn find_largest<T: std::cmp::PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// 16. Trait bounds
fn sum_all<T: std::iter::Sum + Copy>(values: &[T]) -> T
where
    T: Default,
{
    values.iter().copied().sum()
}

// 17. Higher-order functions
fn apply_operation(numbers: &[i32], operation: fn(i32) -> i32) -> Vec<i32> {
    numbers.iter().map(|&x| operation(x)).collect()
}

// 18. Function returning closure
fn create_adder(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x + y
}

// 19. Pattern matching
fn process_number(n: i32) -> String {
    match n {
        5 => String::from("It's five!"),
        10 => String::from("It's ten!"),
        _ => String::from("It's something else"),
    }
}

// 20. Conditional logic
fn check_age(age: u32) {
    if age >= 18 {
        println!("{} years old: Adult", age);
    } else if age >= 13 {
        println!("{} years old: Teenager", age);
    } else {
        println!("{} years old: Child", age);
    }
}

// 21. Early return with Result
fn validate_email(email: &str) -> Result<String, String> {
    if !email.contains('@') {
        return Err(String::from("Missing '@' symbol"));
    }
    if !email.contains('.') {
        return Err(String::from("Missing domain extension"));
    }
    Ok(String::from("Email is valid"))
}

// 22. Variable arguments using slice
fn sum_slice(numbers: &[i32]) -> i32 {
    let mut sum = 0;
    for &num in numbers {
        sum += num;
    }
    sum
}

// 23. Lifetime parameters
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() { s1 } else { s2 }
}

// 24. Pure function
fn pure_add(a: i32, b: i32) -> i32 {
    a + b
}

// 25. Side effects
fn print_with_side_effect(n: i32) {
    for i in 1..=n {
        println!("Iteration {}", i);
    }
}

// MAIN FUNCTION (ONLY FUNCTION CALLS)

pub fn function_examples() {
    println!("=== ALL KINDS OF FUNCTIONS IN RUST ===\n");

    // 1. BASIC FUNCTION
    println!("--- 1. Basic Function ---");
    say_hello();

    // 2. FUNCTION WITH PARAMETERS
    println!("\n--- 2. Function with Parameters ---");
    greet("Alice");
    add_numbers(5, 3);

    // 3. FUNCTION WITH MULTIPLE PARAMETERS
    println!("\n--- 3. Function with Multiple Parameters ---");
    describe_person("Bob", 25, true);

    // 4. FUNCTION WITH RETURN VALUE
    println!("\n--- 4. Function with Return Value ---");
    let sum = add(10, 20);
    println!("Sum: {}", sum);

    let product = multiply(5, 4);
    println!("Product: {}", product);

    // 5. FUNCTION WITH IMPLICIT RETURN
    println!("\n--- 5. Function with Implicit Return (no semicolon) ---");
    let result = get_number();
    println!("Got number: {}", result);

    let computed = compute_square(5);
    println!("Square of 5: {}", computed);

    // 6. FUNCTION RETURNING TUPLE
    println!("\n--- 6. Function Returning Tuple ---");
    let (first, second, third) = get_tuple();
    println!("Tuple values: {}, {}, {}", first, second, third);

    let (min_val, max_val) = find_min_max(vec![5, 2, 8, 1, 9]);
    println!("Min: {}, Max: {}", min_val, max_val);

    // 7. FUNCTION RETURNING MULTIPLE VALUES
    println!("\n--- 7. Function Returning Struct ---");
    let person = create_person("Charlie", 30);
    println!("Created: {} (age: {})", person.name, person.age);

    // 8. FUNCTION WITH OPTION RETURN TYPE
    println!("\n--- 8. Function Returning Option ---");
    match find_user("Alice") {
        Some(user) => println!("Found user: {}", user),
        None => println!("User not found"),
    }

    match find_user("Unknown") {
        Some(user) => println!("Found user: {}", user),
        None => println!("User not found"),
    }

    // 9. FUNCTION WITH RESULT RETURN TYPE
    println!("\n--- 9. Function Returning Result ---");
    match divide(10.0, 2.0) {
        Ok(result) => println!("Division result: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    match divide(10.0, 0.0) {
        Ok(result) => println!("Division result: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    // 10. RECURSIVE FUNCTION
    println!("\n--- 10. Recursive Function ---");
    let factorial = factorial(5);
    println!("Factorial of 5: {}", factorial);

    let fibonacci = fibonacci(6);
    println!("Fibonacci of 6: {}", fibonacci);

    // 11. FUNCTION WITH MUTABLE PARAMETERS
    println!("\n--- 11. Function with Mutable Parameters ---");
    let mut numbers = vec![3, 1, 4, 1, 5];
    println!("Before sort: {:?}", numbers);
    sort_vector(&mut numbers);
    println!("After sort: {:?}", numbers);

    // 12. FUNCTION WITH REFERENCES
    println!("\n--- 12. Function with References ---");
    let string = String::from("Hello");
    print_string_length(&string);
    println!("String still available: {}", string);

    let value = 42;
    print_value(&value);
    println!("Value still available: {}", value);

    // 13. FUNCTION WITH MUTABLE REFERENCES
    println!("\n--- 13. Function with Mutable References ---");
    let mut text = String::from("hello");
    modify_string(&mut text);
    println!("Modified string: {}", text);

    // 14. FUNCTION TAKING OWNERSHIP
    println!("\n--- 14. Function Taking Ownership ---");
    let owned_string = String::from("ownership");
    take_ownership(owned_string);

    let owned_vec = vec![1, 2, 3];
    take_ownership_vec(owned_vec);

    // 15. GENERIC FUNCTIONS
    println!("\n--- 15. Generic Functions ---");
    let max_int = find_largest(&[10, 20, 5, 30]);
    println!("Largest integer: {}", max_int);

    let max_float = find_largest(&[1.5, 2.3, 0.8, 5.1]);
    println!("Largest float: {}", max_float);

    let max_char = find_largest(&['a', 'z', 'b', 'm']);
    println!("Largest char: {}", max_char);

    // 16. FUNCTION WITH TRAIT BOUNDS
    println!("\n--- 16. Function with Trait Bounds ---");
    println!("Sum of integers: {}", sum_all(&[1, 2, 3, 4, 5]));
    println!("Sum of floats: {}", sum_all(&[1.1, 2.2, 3.3]));

    // 17. HIGHER-ORDER FUNCTIONS
    println!("\n--- 17. Higher-Order Functions ---");
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled = apply_operation(&numbers, |x| x * 2);
    println!("Doubled: {:?}", doubled);

    let squared = apply_operation(&numbers, |x| x * x);
    println!("Squared: {:?}", squared);

    // 18. FUNCTION RETURNING FUNCTION
    println!("\n--- 18. Function Returning Closure ---");
    let adder = create_adder(5);
    println!("5 + 3 = {}", adder(3));
    println!("5 + 10 = {}", adder(10));

    // 19. FUNCTION WITH DEFAULT BEHAVIOR
    println!("\n--- 19. Function with Pattern Matching ---");
    let result1 = process_number(5);
    println!("Process 5: {}", result1);

    let result2 = process_number(10);
    println!("Process 10: {}", result2);

    let result3 = process_number(15);
    println!("Process 15: {}", result3);

    // 20. FUNCTION WITH CONDITIONAL LOGIC
    println!("\n--- 20. Function with Conditional Logic ---");
    let age = 25;
    check_age(age);

    let age2 = 16;
    check_age(age2);

    // 21. FUNCTION WITH EARLY RETURN
    println!("\n--- 21. Function with Early Return ---");
    match validate_email("test@example.com") {
        Ok(msg) => println!("{}", msg),
        Err(e) => println!("Error: {}", e),
    }

    match validate_email("invalid") {
        Ok(msg) => println!("{}", msg),
        Err(e) => println!("Error: {}", e),
    }

    // 22. VARIADIC-LIKE FUNCTION (using slice)
    println!("\n--- 22. Function with Variable Arguments (slice) ---");
    println!("Sum of [1,2,3]: {}", sum_slice(&[1, 2, 3]));
    println!("Sum of [10,20,30,40]: {}", sum_slice(&[10, 20, 30, 40]));
    println!("Sum of []: {}", sum_slice(&[]));

    // 23. FUNCTION WITH LIFETIME PARAMETERS
    println!("\n--- 23. Function with Lifetime Parameters ---");
    let string1 = String::from("hello");
    let string2 = String::from("world");
    let result = longest(&string1, &string2);
    println!("Longest string: {}", result);

    // 24. PURE FUNCTION
    println!("\n--- 24. Pure Function (no side effects) ---");
    let a = 5;
    let b = 10;
    let pure_result = pure_add(a, b);
    println!("Pure add: {} + {} = {}", a, b, pure_result);

    // 25. FUNCTION WITH SIDE EFFECTS
    println!("\n--- 25. Function with Side Effects ---");
    print_with_side_effect(3);

    println!("\n=== END OF FUNCTIONS EXAMPLES ===");
}
