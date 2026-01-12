pub fn type_of_print_function() {
    // 1. print! - Prints to stdout without newline
    print!("Hello");
    print!(" "); // Adding space between words
    print!("World");
    print!("\n"); // Manually adding newline

    // 2. println! - Prints to stdout with newline
    println!("This is println!");

    // 3. eprint! - Prints to stderr without newline
    eprint!("This is an error message");
    eprint!("\n");

    // 4. eprintln! - Prints to stderr with newline
    eprintln!("This is an error message with newline");

    println!("\n--- Formatting Examples ---");

    // 5. Basic string interpolation with {}
    let name = "Alice";
    println!("Hello, {}!", name);

    // 6. Multiple placeholders
    let age = 30;
    println!("{} is {} years old", name, age);

    // 7. Named arguments
    println!("{name} is {age} years old");

    // 8. Positional arguments
    println!("{0} is {1} years old, {0} lives in a city", name, age);

    // 9. Debug formatting with {:?}
    let numbers = vec![1, 2, 3, 4, 5];
    println!("Debug format: {:?}", numbers);

    // 10. Pretty debug formatting with {:#?}
    println!("Pretty debug format: {:#?}", numbers);

    // 11. Display formatting with {} (default)
    let value = 42;
    println!("Display: {}", value);

    // 12. Hexadecimal formatting with {:x}
    println!("Hexadecimal: {:x}", 255);

    // 13. Uppercase hexadecimal with {:X}
    println!("Uppercase hex: {:X}", 255);

    // 14. Binary formatting with {:b}
    println!("Binary: {:b}", 15);

    // 15. Octal formatting with {:o}
    println!("Octal: {:o}", 64);

    // 16. Decimal formatting with {:}
    println!("Decimal: {}", 42);

    // 17. Floating point with default precision
    let pi = 3.14159265;
    println!("Float: {}", pi);

    // 18. Floating point with fixed precision {:.*}
    println!("Float with 2 decimals: {:.2}", pi);

    // 19. Exponential notation with {:e}
    println!("Exponential: {:e}", 12345.0);

    // 20. Uppercase exponential with {:E}
    println!("Uppercase exponential: {:E}", 12345.0);

    // 21. Width specifier (pad with spaces)
    println!("Width 10: |{:10}|", "hello");

    // 22. Left align with <
    println!("Left align: |{:<10}|", "hello");

    // 23. Right align with > (default)
    println!("Right align: |{:>10}|", "hello");

    // 24. Center align with ^
    println!("Center align: |{:^10}|", "hello");

    // 25. Pad with zeros
    println!("Zero padded: {:05}", 42);

    // 26. Pad with custom character
    println!("Padded with dots: |{:.*}|", 10, "test");

    // 27. Combining width and precision
    println!("Width and precision: {:10.2}", 3.14159);

    // 28. Pointer formatting with {:p}
    let x = 5;
    println!("Pointer: {:p}", &x);

    // 29. String formatting with {:s} (requires &str)
    let text = "hello";
    println!("String: {:}", text);

    println!("\n--- Struct and Complex Types ---");

    // 30. Debug trait for structs (must derive Debug)
    #[derive(Debug)]
    struct Person {
        name: String,
        age: u32,
    }

    let person = Person {
        name: "Bob".to_string(),
        age: 25,
    };

    println!("Debug struct: {:?}", person);
    println!("Pretty debug struct:\n{:#?}", person);

    println!("\n--- Using dbg! macro ---");

    // 31. dbg! macro - prints variable name and value to stderr
    let result = 5 + 6;
    dbg!(result);

    // 32. dbg! returns the value it printed
    let x = dbg!(3 * 4);
    println!("Value from dbg: {}", x);

    println!("\n--- Error Messages ---");

    // 33. Printing errors using eprintln!
    eprintln!("Warning: This is printed to stderr");

    // 34. Panic with formatted message
    // panic!("Error: Something went wrong with {}", value);

    println!("\n--- Advanced Formatting ---");

    // 35. Using format! to create a String without printing
    let formatted = format!("Result: {}", 42);
    println!("Formatted string: {}", formatted);

    // 36. Using write! macro (requires std::fmt::Write)
    use std::fmt::Write as FmtWrite;
    let mut output = String::new();
    writeln!(&mut output, "Line 1").unwrap();
    writeln!(&mut output, "Line 2").unwrap();
    println!("Written output:\n{}", output);

    // 37. Escape sequences
    println!("\nEscape sequences:");
    println!("Tab:\tSeparated by tab");
    println!("Newline:\nOn next line");
    println!("Backslash: \\");
    println!("Quote: \"Hello\"");
    println!("Single quote: \'");

    // 38. Raw strings
    println!(r#"Raw string: C:\Users\test\file.txt"#);

    // 39. Multi-line strings
    println!(
        "Multi-line:\n\
         Line 1\n\
         Line 2"
    );

    // 40. Tuple printing
    let tuple = (1, "two", 3.0);
    println!("Tuple debug: {:?}", tuple);
}
