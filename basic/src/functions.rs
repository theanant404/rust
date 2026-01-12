fn check_number(num: i32) {
    if num > 0 {
        println!("Number {} is positive", num);
    } else if num < 0 {
        println!("Number {} is negative", num);
    } else {
        println!("Number is zero");
    }
}

fn check_age(age: u32) {
    if age >= 18 {
        println!("Age {}: Adult", age);
    } else if age >= 13 {
        println!("Age {}: Teenager", age);
    } else {
        println!("Age {}: Child", age);
    }
}

fn get_grade(score: u32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else if score >= 60 {
        "D"
    } else {
        "F"
    }
}

fn describe_value(num: i32) -> String {
    if num % 2 == 0 {
        String::from("Even")
    } else {
        String::from("Odd")
    }
}

fn match_number(num: i32) {
    match num {
        0 => println!("Zero"),
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Other number: {}", num),
    }
}

fn match_color(color: &str) {
    match color {
        "red" => println!("Color: Red 🔴"),
        "green" => println!("Color: Green 🟢"),
        "blue" => println!("Color: Blue 🔵"),
        _ => println!("Unknown color: {}", color),
    }
}

fn get_day_name(day: u32) -> String {
    match day {
        1 => String::from("Monday"),
        2 => String::from("Tuesday"),
        3 => String::from("Wednesday"),
        4 => String::from("Thursday"),
        5 => String::from("Friday"),
        6 => String::from("Saturday"),
        7 => String::from("Sunday"),
        _ => String::from("Invalid day"),
    }
}

fn match_range(num: i32) {
    match num {
        0..=10 => println!("{} is between 0-10", num),
        11..=20 => println!("{} is between 11-20", num),
        21..=30 => println!("{} is between 21-30", num),
        _ => println!("{} is outside ranges", num),
    }
}

fn check_option(value: Option<i32>) {
    match value {
        Some(num) => println!("Found value: {}", num),
        None => println!("No value found"),
    }
}

fn process_result(result: Result<i32, String>) {
    match result {
        Ok(num) => println!("Success: {}", num),
        Err(e) => println!("Error: {}", e),
    }
}

fn check_boolean(condition: bool) {
    if condition {
        println!("Condition is true");
    } else {
        println!("Condition is false");
    }
}

fn check_multiple_conditions(a: i32, b: i32) {
    if a > 0 && b > 0 {
        println!("Both are positive");
    } else if a > 0 || b > 0 {
        println!("At least one is positive");
    } else {
        println!("Both are negative or zero");
    }
}

fn logical_not(value: bool) {
    if !value {
        println!("Not true");
    } else {
        println!("Is true");
    }
}

fn nested_if(age: u32, has_license: bool) {
    if age >= 18 {
        if has_license {
            println!("Can drive legally");
        } else {
            println!("Adult but no license");
        }
    } else {
        println!("Too young to drive");
    }
}

fn iflet_option(value: Option<i32>) {
    if let Some(num) = value {
        println!("Got value: {}", num);
    } else {
        println!("No value");
    }
}

fn iflet_result(result: Result<String, String>) {
    if let Ok(msg) = result {
        println!("Success: {}", msg);
    } else {
        println!("Failed");
    }
}

fn loop_basic() {
    let mut counter = 0;
    loop {
        println!("Loop iteration: {}", counter);
        counter += 1;
        if counter >= 3 {
            break;
        }
    }
}

fn loop_with_break() {
    let mut counter = 0;
    loop {
        if counter == 5 {
            println!("Breaking at {}", counter);
            break;
        }
        println!("Counter: {}", counter);
        counter += 1;
    }
}

fn loop_with_continue() {
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 3 {
            println!("Skipping 3");
            continue;
        }
        println!("Loop counter: {}", counter);
        if counter >= 5 {
            break;
        }
    }
}

fn loop_return_value() -> i32 {
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2;
        }
    };
    result
}

fn nested_loops() {
    for i in 1..=3 {
        for j in 1..=3 {
            println!("i: {}, j: {}", i, j);
        }
    }
}

fn while_loop() {
    let mut num = 1;
    while num <= 5 {
        println!("While: {}", num);
        num += 1;
    }
}

fn while_condition() {
    let mut value = 10;
    while value > 0 {
        if value % 2 == 0 {
            println!("Even: {}", value);
        }
        value -= 1;
    }
}

fn for_range() {
    for i in 1..5 {
        println!("For loop (1..5): {}", i);
    }
}

fn for_range_inclusive() {
    for i in 1..=5 {
        println!("For loop (1..=5): {}", i);
    }
}

fn for_reverse() {
    for i in (1..=5).rev() {
        println!("Reverse: {}", i);
    }
}

fn for_array() {
    let arr = [10, 20, 30, 40, 50];
    for num in arr {
        println!("Array element: {}", num);
    }
}

fn for_vector() {
    let vec = vec![1, 2, 3, 4, 5];
    for (index, value) in vec.iter().enumerate() {
        println!("Index: {}, Value: {}", index, value);
    }
}

fn for_string() {
    let text = "Rust";
    for ch in text.chars() {
        println!("Char: {}", ch);
    }
}

fn match_tuple(tuple: (i32, i32)) {
    match tuple {
        (0, 0) => println!("Origin"),
        (x, 0) => println!("On x-axis: {}", x),
        (0, y) => println!("On y-axis: {}", y),
        (x, y) => println!("Point: ({}, {})", x, y),
    }
}

fn match_enum(value: Color) {
    match value {
        Color::Red => println!("It's red"),
        Color::Green => println!("It's green"),
        Color::Blue => println!("It's blue"),
    }
}

fn match_guard(num: i32) {
    match num {
        n if n < 0 => println!("{} is negative", n),
        n if n == 0 => println!("{} is zero", n),
        n if n > 0 && n % 2 == 0 => println!("{} is positive even", n),
        n if n > 0 && n % 2 != 0 => println!("{} is positive odd", n),
        _ => println!("Something else"),
    }
}

fn match_or_pattern(num: i32) {
    match num {
        1 | 2 | 3 => println!("One, two, or three"),
        4 | 5 | 6 => println!("Four, five, or six"),
        _ => println!("Other number"),
    }
}

fn ternary_like() -> String {
    let age = 20;
    let status = if age >= 18 { "Adult" } else { "Minor" };
    String::from(status)
}

fn match_option_and_unwrap(value: Option<i32>) -> i32 {
    match value {
        Some(num) => num,
        None => 0,
    }
}

// Enum for demonstration
#[derive(Debug)]
enum Color {
    Red,
    Green,
    Blue,
}

// MAIN FUNCTION - ONLY FUNCTION CALLS

pub fn functions_examples() {
    println!("=== ALL KINDS OF CONTROL FLOW IN RUST ===\n");

    // 1. IF STATEMENT

    println!("--- 1. If Statement ---");
    check_number(5);
    check_number(-3);
    check_number(0);

    // 2. IF-ELSE-IF-ELSE

    println!("\n--- 2. If-Else-If-Else ---");
    check_age(25);
    check_age(15);
    check_age(8);

    // 3. IF WITH RETURN VALUE

    println!("\n--- 3. If with Return Value ---");
    let score = 85;
    let grade = get_grade(score);
    println!("Score {} gets grade: {}", score, grade);

    // 4. IF WITH EXPRESSION

    println!("\n--- 4. If as Expression ---");
    let number = 10;
    let result = describe_value(number);
    println!("Number {} is: {}", number, result);

    // 5. MATCH STATEMENT

    println!("\n--- 5. Match Statement ---");
    match_number(0);
    match_number(1);
    match_number(5);

    // 6. MATCH WITH STRING

    println!("\n--- 6. Match with String ---");
    match_color("red");
    match_color("blue");
    match_color("yellow");

    // 7. MATCH WITH RANGE

    println!("\n--- 7. Match with Range ---");
    match_range(5);
    match_range(15);
    match_range(25);
    match_range(100);

    // 8. MATCH WITH OPTION

    println!("\n--- 8. Match with Option ---");
    let value: Option<i32> = Some(42);
    check_option(value);
    let empty: Option<i32> = None;
    check_option(empty);

    // 9. MATCH WITH RESULT

    println!("\n--- 9. Match with Result ---");
    let ok_result: Result<i32, String> = Ok(100);
    process_result(ok_result);
    let err_result: Result<i32, String> = Err(String::from("Something went wrong"));
    process_result(err_result);

    // 10. LOGICAL OPERATORS (&&, ||, !)

    println!("\n--- 10. Logical Operators ---");
    check_boolean(true);
    check_boolean(false);

    // 11. MULTIPLE CONDITIONS

    println!("\n--- 11. Multiple Conditions (AND, OR) ---");
    check_multiple_conditions(5, 10);
    check_multiple_conditions(5, -3);
    check_multiple_conditions(-2, -4);

    // 12. LOGICAL NOT

    println!("\n--- 12. Logical NOT ---");
    logical_not(true);
    logical_not(false);

    // 13. NESTED IF

    println!("\n--- 13. Nested If ---");
    nested_if(25, true);
    nested_if(25, false);
    nested_if(16, true);

    // 14. IF-LET (if let Some)

    println!("\n--- 14. If-Let with Option ---");
    let some_value = Some(99);
    iflet_option(some_value);
    iflet_option(None);

    // 15. IF-LET WITH RESULT

    println!("\n--- 15. If-Let with Result ---");
    let success: Result<String, String> = Ok(String::from("Operation successful"));
    iflet_result(success);
    let failure: Result<String, String> = Err(String::from("Operation failed"));
    iflet_result(failure);

    // 16. INFINITE LOOP

    println!("\n--- 16. Infinite Loop with Break ---");
    loop_basic();

    // 17. LOOP WITH BREAK

    println!("\n--- 17. Loop with Break ---");
    loop_with_break();

    // 18. LOOP WITH CONTINUE

    println!("\n--- 18. Loop with Continue ---");
    loop_with_continue();

    // 19. LOOP RETURNING VALUE

    println!("\n--- 19. Loop Returning Value ---");
    let loop_result = loop_return_value();
    println!("Loop returned: {}", loop_result);

    // 20. NESTED LOOPS

    println!("\n--- 20. Nested Loops ---");
    nested_loops();

    // 21. WHILE LOOP

    println!("\n--- 21. While Loop ---");
    while_loop();

    // 22. WHILE WITH CONDITION

    println!("\n--- 22. While with Condition ---");
    while_condition();

    // 23. FOR LOOP (Range 1..5)

    println!("\n--- 23. For Loop (Range 1..5) ---");
    for_range();

    // 24. FOR LOOP (Range 1..=5 Inclusive)

    println!("\n--- 24. For Loop (Range 1..=5 Inclusive) ---");
    for_range_inclusive();

    // 25. FOR LOOP REVERSE

    println!("\n--- 25. For Loop Reverse ---");
    for_reverse();

    // 26. FOR LOOP WITH ARRAY

    println!("\n--- 26. For Loop with Array ---");
    for_array();

    // 27. FOR LOOP WITH VECTOR (enumerate)

    println!("\n--- 27. For Loop with Vector (enumerate) ---");
    for_vector();

    // 28. FOR LOOP WITH STRING CHARS

    println!("\n--- 28. For Loop with String Characters ---");
    for_string();

    // 29. MATCH WITH TUPLE DESTRUCTURING

    println!("\n--- 29. Match with Tuple Destructuring ---");
    match_tuple((0, 0));
    match_tuple((5, 0));
    match_tuple((0, 3));
    match_tuple((2, 4));

    // 30. MATCH WITH ENUM

    println!("\n--- 30. Match with Enum ---");
    match_enum(Color::Red);
    match_enum(Color::Green);
    match_enum(Color::Blue);

    // 31. MATCH GUARD

    println!("\n--- 31. Match Guard (if condition) ---");
    match_guard(-5);
    match_guard(0);
    match_guard(4);
    match_guard(7);

    // 32. MATCH WITH OR PATTERN

    println!("\n--- 32. Match with OR Pattern (|) ---");
    match_or_pattern(1);
    match_or_pattern(5);
    match_or_pattern(10);

    // 33. TERNARY-LIKE EXPRESSION

    println!("\n--- 33. Ternary-Like Expression ---");
    let status = ternary_like();
    println!("Status: {}", status);

    // 34. MATCH UNWRAP

    println!("\n--- 34. Match to Unwrap Option ---");
    let value1 = Some(42);
    let unwrapped = match_option_and_unwrap(value1);
    println!("Unwrapped value: {}", unwrapped);

    let value2: Option<i32> = None;
    let unwrapped2 = match_option_and_unwrap(value2);
    println!("Unwrapped value: {}", unwrapped2);

    // 35. GET DAY NAME (Another match example)

    println!("\n--- 35. Match to Get Day Name ---");
    let day_name = get_day_name(3);
    println!("Day 3: {}", day_name);

    println!("\n=== END OF CONTROL FLOW EXAMPLES ===");
}
