/**
 * Enumerations (enums) module.
 * This module defines various enums used throughout the application. Enums are a powerful feature in Rust that allow you to define a type by enumerating its possible variants.
 *
 */

// Creating an enum named 'Color' with variants Red, Green, Blue, Yellow, Black, White, Orange, Purple, Brown, and Gray.
#[derive(Debug)]
enum Color {
    Red,
    Green,
    Blue,
    Yellow,
    Black,
    White,
    Orange,
    Purple,
    Brown,
    Gray,
}
impl Color {
    // Method to get the name of the color as a string
    fn name(&self) -> &str {
        match self {
            Color::Red => "Red",
            Color::Green => "Green",
            Color::Blue => "Blue",
            Color::Yellow => "Yellow",
            Color::Black => "Black",
            Color::White => "White",
            Color::Orange => "Orange",
            Color::Purple => "Purple",
            Color::Brown => "Brown",
            Color::Gray => "Gray",
        }
    }
}

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}
impl Shape {
    fn new_circle(radius: f64) -> Self {
        Shape::Circle(radius)
    }
    fn new_square(side: f64) -> Self {
        Shape::Square(side)
    }
    fn new_rectangle(width: f64, height: f64) -> Self {
        Shape::Rectangle(width, height)
    }
    fn new_triangle(a: f64, b: f64, c: f64) -> Self {
        Shape::Triangle(a, b, c)
    }
    // Method to calculate the area of the shape in one function
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
            Shape::Square(side) => side * side,
            Shape::Rectangle(width, height) => width * height,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}
/**
 * Optional Enums Example Function
 */
fn get_user_phone_number(user_id: u32) -> Option<String> {
    let phone_number = String::from("123-456-7890");
    if user_id == 1 {
        return Some(phone_number);
    } else {
        return None;
    }
}

/**
 * Result Enums
 */
enum DivisionResult {
    Success(f64),
    Error(String),
}
fn divide_numbers(a: f64, b: f64) -> DivisionResult {
    if b == 0.0 {
        DivisionResult::Error(String::from("Division by zero is not allowed"))
    } else {
        DivisionResult::Success(a / b)
    }
}
/**
 * Generic Enums Example Function
 */
fn print_enum_example<T: std::fmt::Display>(value: T) -> T {
    // println!("Enum value: {:?}", value);
    value
}
// Example function to demonstrate the usage of enums
fn use_print_enum_example() {
    let x: i32 = 10;
    let y: f64 = 20.5;
    let value = print_enum_example(x);
    let color = print_enum_example(y);
    println!("Generic Enum value: {}", value);
    println!("Generic Enum color: {:?}", color);
}
pub fn enums_example() {
    // Example usage of the Color enum

    let favorite_color = Color::Black;

    match favorite_color {
        Color::Red => println!("Your favorite color is Red!"),
        Color::Green => println!("Your favorite color is Green!"),
        Color::Blue => println!("Your favorite color is Blue!"),
        Color::Yellow => println!("Your favorite color is Yellow!"),
        Color::Black => println!("Your favorite color is Black!"),
        Color::White => println!("Your favorite color is White!"),
        Color::Orange => println!("Your favorite color is Orange!"),
        Color::Purple => println!("Your favorite color is Purple!"),
        Color::Brown => println!("Your favorite color is Brown!"),
        Color::Gray => println!("Your favorite color is Gray!"),
    }

    println!("The name of the color is: {}", favorite_color.name());

    let circle = Shape::new_circle(5.0);
    println!("Circle: {:?}", circle);
    let square = Shape::new_square(4.0);
    println!("Square: {:?}", square);
    let rectangle = Shape::new_rectangle(3.0, 6.0);
    println!("Rectangle: {:?}", rectangle);
    let triangle = Shape::new_triangle(3.0, 4.0, 5.0);
    println!("Triangle: {:?}", triangle);
    println!("Area of the triangle: {}", triangle.area());

    // Example usage of the Option enum
    let user_id = 1;
    let data = get_user_phone_number(user_id);
    println!(
        "User phone number: {:?}",
        data.unwrap_or(String::from("No phone number found"))
    );
    match get_user_phone_number(user_id) {
        Some(number) => println!("User phone number: {}", number),
        None => println!("No phone number found"),
    }
    // Example usage of the Result enum
    let result = divide_numbers(10.0, 0.0);
    match result {
        DivisionResult::Success(value) => println!("Division result: {}", value),
        DivisionResult::Error(message) => println!("Error: {}", message),
    }
    //
    use_print_enum_example();
}
