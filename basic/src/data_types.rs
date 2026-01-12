pub fn data_types_examples() {
    println!(" ALL RUST DATA TYPES \n");

    // 1. SCALAR TYPES

    println!("--- 1. SCALAR TYPES ---\n");

    // 1.1 UNSIGNED INTEGERS
    println!("1.1 Unsigned Integers (u8, u16, u32, u64, u128):");
    let u8_var: u8 = 255;
    let u16_var: u16 = 65_535;
    let u32_var: u32 = 4_294_967_295;
    let u64_var: u64 = 18_446_744_073_709_551_615;
    let u128_var: u128 = 340_282_366_920_938_463_463_374_607_431_768_211_455;
    println!("u8: {} (0-255)", u8_var);
    println!("u16: {} (0-65,535)", u16_var);
    println!("u32: {} (0-4,294,967,295)", u32_var);
    println!("u64: {} (0-18,446,744,073,709,551,615)", u64_var);
    println!("u128: {} (very large)", u128_var);

    // 1.2 SIGNED INTEGERS
    println!("\n1.2 Signed Integers (i8, i16, i32, i64, i128):");
    let i8_var: i8 = -128;
    let i16_var: i16 = -32_768;
    let i32_var: i32 = -2_147_483_648;
    let i64_var: i64 = -9_223_372_036_854_775_808;
    let i128_var: i128 = -170_141_183_460_469_231_731_687_303_715_884_105_728;
    println!("i8: {} (-128 to 127)", i8_var);
    println!("i16: {} (-32,768 to 32,767)", i16_var);
    println!("i32: {} (default integer)", i32_var);
    println!(
        "i64: {} (-9,223,372,036,854,775,808 to 9,223,372,036,854,775,807)",
        i64_var
    );
    println!("i128: {} (very large range)", i128_var);

    // 1.3 ARCHITECTURE-DEPENDENT INTEGERS
    println!("\n1.3 Architecture-Dependent Integers (isize, usize):");
    let isize_var: isize = -1000;
    let usize_var: usize = 1000;
    println!("isize: {} (depends on system architecture)", isize_var);
    println!("usize: {} (depends on system architecture)", usize_var);

    // 1.4 FLOATING-POINT NUMBERS
    println!("\n1.4 Floating-Point Numbers (f32, f64):");
    let f32_var: f32 = 3.14;
    let f64_var: f64 = 2.71828;
    let f32_scientific: f32 = 1.23e-4;
    let f64_scientific: f64 = 5.67e8;
    println!("f32: {} (32-bit float)", f32_var);
    println!("f64: {} (64-bit float, default)", f64_var);
    println!("f32 scientific: {}", f32_scientific);
    println!("f64 scientific: {}", f64_scientific);

    // Special floating-point values
    let infinity: f64 = f64::INFINITY;
    let neg_infinity: f64 = f64::NEG_INFINITY;
    let nan: f64 = f64::NAN;
    println!("Infinity: {}", infinity);
    println!("Negative Infinity: {}", neg_infinity);
    println!("NaN (Not a Number): {}", nan);

    // 1.5 BOOLEAN
    println!("\n1.5 Boolean (bool):");
    let bool_true: bool = true;
    let bool_false: bool = false;
    println!("true: {}", bool_true);
    println!("false: {}", bool_false);

    // Boolean operations
    let and_result = true && false;
    let or_result = true || false;
    let not_result = !true;
    println!("true && false = {}", and_result);
    println!("true || false = {}", or_result);
    println!("!true = {}", not_result);

    // 1.6 CHARACTER
    println!("\n1.6 Character (char):");
    let char_ascii: char = 'A';
    let char_num: char = '5';
    let char_special: char = '!';
    let char_emoji: char = '😊';
    let char_unicode: char = '█';
    println!("ASCII: '{}'", char_ascii);
    println!("Number char: '{}'", char_num);
    println!("Special: '{}'", char_special);
    println!("Emoji: '{}'", char_emoji);
    println!("Unicode block: '{}'", char_unicode);

    // 1.7 String Slices (&str)
    println!("\n1.7 String Slices (&str):");
    let str_literal: &str = "Hello, Rust!"; // this is a string slice (&str) type this is immutable by default (mins the ownership concept for now )
    println!("String literal: {}", str_literal);
    println!("Length: {}", str_literal.len());
    println!("First char: {}", str_literal.chars().next().unwrap());
    println!("Contains 'Rust': {}", str_literal.contains("Rust"));
    println!("Uppercase: {}", str_literal.to_uppercase());
    println!("Lowercase: {}", str_literal.to_lowercase());
    println!(
        "Replace 'Rust' with 'World': {}",
        str_literal.replace("Rust", "World")
    );
    // String
    let owned_string: String = String::from("Owned String");
    println!("Owned String: {}", owned_string);
    println!("Length: {}", owned_string.len());
    // 1.8 UNIT TYPE
    println!("\n1.8 Unit Type (()) :");
    let unit: () = ();
    println!("Unit value: {:?}", unit);
    println!("Unit type represents an empty value or no value at all.");

    // 2. COMPOUND TYPES: TUPLES

    println!("\n--- 2. COMPOUND TYPES: TUPLES ---\n");

    // 2.1 BASIC TUPLE
    println!("2.1 Basic Tuple:");
    let tuple: (i32, f64, char) = (500, 6.4, 'z');
    println!("Tuple: {:?}", tuple);
    println!("First: {}", tuple.0);
    println!("Second: {}", tuple.1);
    println!("Third: {}", tuple.2);
    let emp_info: (String, u32, f64) = (String::from("Alice"), 30, 5.7);
    let employee_name = emp_info.0;
    let employee_age = emp_info.1;
    let employee_height = emp_info.2;
    // destructuring
    let (employee_name, employee_age, employee_height) = emp_info;
    println!(
        "Employee Info: Name: {}, Age: {}, Height: {}",
        employee_name, employee_age, employee_height
    );
    // 2.2 TUPLE WITH DESTRUCTURING
    println!("\n2.2 Tuple Destructuring:");
    let (x, y, z) = tuple;
    println!("x: {}, y: {}, z: {}", x, y, z);

    // 2.3 MIXED TYPE TUPLE
    println!("\n2.3 Mixed Type Tuple:");
    let mixed: (bool, i32, f64, char, String) = (true, 42, 3.14, 'a', String::from("hello"));
    println!("Mixed tuple: {:?}", mixed);

    // 2.4 TUPLE WITH SINGLE ELEMENT (requires comma)
    println!("\n2.4 Single Element Tuple:");
    let single: (i32,) = (5,);
    println!("Single element tuple: {:?}", single);

    // 2.5 EMPTY TUPLE (unit type)
    println!("\n2.5 Empty Tuple (Unit Type):");
    let empty: () = ();
    println!("Empty tuple: {:?}", empty);

    // 2.6 NESTED TUPLE
    println!("\n2.6 Nested Tuple:");
    let nested: (i32, (f64, char)) = (5, (6.4, 'x'));
    println!("Nested tuple: {:?}", nested);
    println!("Nested access: {}", nested.1.0);

    // 3. COMPOUND TYPES: ARRAYS

    println!("\n--- 3. COMPOUND TYPES: ARRAYS ---\n");

    // 3.1 BASIC ARRAY
    println!("3.1 Basic Array:");
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {:?}", arr);
    println!("Length: {}", arr.len());
    println!("First element: {}", arr[0]);
    println!("Last element: {}", arr[arr.len() - 1]);

    // 3.2 ARRAY INITIALIZATION WITH SAME VALUE
    println!("\n3.2 Array with Same Values:");
    let arr_same: [i32; 5] = [3; 5];
    println!("Array [3; 5]: {:?}", arr_same);

    // 3.3 ARRAY OF DIFFERENT TYPES
    println!("\n3.3 Array of Floats:");
    let arr_float: [f64; 3] = [1.1, 2.2, 3.3];
    println!("Float array: {:?}", arr_float);

    // 3.4 ARRAY OF CHARACTERS
    println!("\n3.4 Array of Characters:");
    let arr_char: [char; 4] = ['a', 'b', 'c', 'd'];
    println!("Char array: {:?}", arr_char);

    // 3.5 ARRAY SLICING
    println!("\n3.5 Array Slicing:");
    let arr_slice = &arr[1..4];
    println!("Slice [1..4]: {:?}", arr_slice);

    // 4. VECTORS (Dynamic Arrays)

    println!("\n--- 4. VECTORS (Dynamic Arrays) ---\n");

    // 4.1 BASIC VECTOR
    println!("4.1 Basic Vector:");
    let mut vec: Vec<i32> = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(3);
    println!("Vector: {:?}", vec);
    println!("Length: {}", vec.len());

    // 4.2 VECTOR WITH MACRO
    println!("\n4.2 Vector with Macro:");
    let vec_macro = vec![1, 2, 3, 4, 5];
    println!("Vec macro: {:?}", vec_macro);

    // 4.3 VECTOR OF DIFFERENT TYPES
    println!("\n4.3 Vector of Strings:");
    let vec_string: Vec<String> = vec![
        String::from("hello"),
        String::from("world"),
        String::from("rust"),
    ];
    println!("String vector: {:?}", vec_string);

    // 4.4 VECTOR OPERATIONS
    println!("\n4.4 Vector Operations:");
    let mut vec_ops = vec![10, 20, 30];
    vec_ops.push(40);
    println!("After push: {:?}", vec_ops);
    let popped = vec_ops.pop();
    println!("After pop: {:?}, popped: {:?}", vec_ops, popped);

    // 4.5 VECTOR ITERATION
    println!("\n4.5 Vector Iteration:");
    for item in &vec_ops {
        println!("Item: {}", item);
    }

    // 5. STRINGS

    println!("\n--- 5. STRINGS ---\n");

    // 5.1 STRING SLICE (&str)
    println!("5.1 String Slice (&str):");
    let str_literal: &str = "Hello, Rust!";
    println!("String literal: {}", str_literal);
    println!("Length: {}", str_literal.len());

    // 5.2 OWNED STRING (String)
    println!("\n5.2 Owned String:");
    let owned_string: String = String::from("Hello, World!");
    println!("Owned string: {}", owned_string);
    println!("Length: {}", owned_string.len());

    // 5.3 STRING CONVERSIONS
    println!("\n5.3 String Conversions:");
    let str_to_string = "convert".to_string();
    println!("&str to String: {}", str_to_string);

    let string_to_str: &str = &owned_string;
    println!("String to &str: {}", string_to_str);

    // 5.4 STRING OPERATIONS
    println!("\n5.4 String Operations:");
    let mut str_ops = String::from("Hello");
    str_ops.push(' ');
    str_ops.push_str("Rust");
    println!("After push operations: {}", str_ops);

    let concatenated = format!("{} {}", "Rust", "is awesome");
    println!("Format macro: {}", concatenated);

    // 5.5 STRING SLICING
    println!("\n5.5 String Slicing:");
    let text = "Hello";
    let slice = &text[0..3];
    println!("Slice [0..3]: {}", slice);

    // 6. ENUMS

    println!("\n--- 6. ENUMS ---\n");

    // 6.1 BASIC ENUM
    println!("6.1 Basic Enum:");
    enum Color {
        Red,
        Green,
        Blue,
    }
    let color: Color = Color::Blue;
    match color {
        Color::Red => println!("Color is Red"),
        Color::Green => println!("Color is Green"),
        Color::Blue => println!("Color is Blue"),
    }
    println!("Enum Color created");

    // 6.2 ENUM WITH DATA
    println!("\n6.2 Enum with Associated Data:");
    enum IpAddrKind {
        V4(String),
        V6(String),
    }
    let ipv4 = IpAddrKind::V4(String::from("127.0.0.1"));
    let ipv6 = IpAddrKind::V6(String::from("::1"));
    println!("IPv4: {:?}, IPv6: {:?}", "127.0.0.1", "::1");

    // 6.3 OPTION ENUM
    println!("\n6.3 Option Enum (Some, None):");
    let some_number: Option<i32> = Some(5);
    let some_string: Option<&str> = Some("a string");
    let absent_number: Option<i32> = None;
    println!("Some number: {:?}", some_number);
    println!("Some string: {:?}", some_string);
    println!("None: {:?}", absent_number);

    // 6.4 RESULT ENUM
    println!("\n6.4 Result Enum (Ok, Err):");
    let ok_result: Result<i32, String> = Ok(42);
    let err_result: Result<i32, String> = Err(String::from("error occurred"));
    println!("Ok result: {:?}", ok_result);
    println!("Err result: {:?}", err_result);

    // 7. STRUCTS

    println!("\n--- 7. STRUCTS ---\n");

    // 7.1 NAMED STRUCT
    println!("7.1 Named Struct:");
    #[derive(Debug)]
    struct Person {
        name: String,
        age: u32,
        height: f64,
    }

    let person = Person {
        name: String::from("Alice"),
        age: 30,
        height: 5.7,
    };
    println!("Person: {:?}", person);
    println!("Name: {}, Age: {}", person.name, person.age);

    // 7.2 TUPLE STRUCT
    println!("\n7.2 Tuple Struct:");
    struct Point(i32, i32, i32);
    let point = Point(10, 20, 30);
    println!("Point: ({}, {}, {})", point.0, point.1, point.2);

    // 7.3 UNIT STRUCT
    println!("\n7.3 Unit Struct:");
    struct Marker;
    let _marker = Marker;
    println!("Unit struct created");

    // 8. CUSTOM TYPES WITH impl

    println!("\n--- 8. CUSTOM TYPES WITH METHODS ---\n");

    let rectangle = Rectangle {
        width: 10,
        height: 20,
    };
    println!("Rectangle area: {}", rectangle.area());

    // 9. TYPE ALIASES

    println!("\n--- 9. TYPE ALIASES ---\n");
    type KiloMeters = i32;
    let distance: KiloMeters = 100;
    println!("Distance: {} km", distance);

    // 10. NEVER TYPE

    println!("\n--- 10. Function Return Types ---\n");
    let result = get_number(true);
    println!("Result: {}", result);

    println!("\n END OF DATA TYPES EXAMPLES ");
}

// CUSTOM STRUCT WITH IMPLEMENTATION

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

fn get_number(condition: bool) -> i32 {
    if condition { 42 } else { 99 }
}
