/**
 * Structs:- A struct (short for "structure") in Rust is a custom data type that allows you to group related data together. Structs are similar to classes in other programming languages but do not have methods or inheritance. They are used to create complex data types that can hold multiple values of different types.
 *
 */

// Define a struct named 'Person' with three fields: name, age, is_student, gender, address, phone_number, email, height, weight, is_employed, is_married, nationality, occupation, salary, and hobbies.
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
    is_student: bool,
    gender: String,
    address: String,
    phone_number: String,
    email: String,
    height: f32,
    weight: f32,
    is_employed: bool,
    is_married: bool,
    nationality: String,
    occupation: String,
    salary: f64,
    hobbies: Vec<String>,
}
struct Rectangle {
    width: u32,
    height: u32,
}
fn area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

pub fn structs_example() {
    // Create an instance of the Person struct
    let person1 = Person {
        name: String::from("Alice"),
        age: 30,
        is_student: false,
        gender: String::from("Female"),
        address: String::from("123 Main St, Cityville"),
        phone_number: String::from("123-456-7890"),
        email: String::from("alice@example.com"),
        height: 5.6,
        weight: 130.0,
        is_employed: true,
        is_married: false,
        nationality: String::from("American"),
        occupation: String::from("Engineer"),
        salary: 75000.0,
        hobbies: vec![String::from("Reading"), String::from("Hiking")],
    };
    // Print some details about the person
    // printing complete struct
    println!("Person Details: {:?}", person1);
    println!("Name: {}", person1.name);
    println!("Age: {}", person1.age);
    println!("Email: {}", person1.email);

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
    let square = Rectangle::square(20);
    println!(
        "The square has width {} and height {}.",
        square.width, square.height
    );
}
