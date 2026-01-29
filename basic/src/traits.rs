/**
 * Traits:- Traits are a way to define shared behavior in Rust. They are similar to interfaces in other programming languages.
 * Traits allow you to define methods that can be implemented by different types, enabling polymorphism and code reuse.
 * Traits can also be used to define operator overloading, allowing you to customize the behavior of operators for your types.
 * Here are some key points about traits in Rust:
 * 1. Defining Traits: You can define a trait using the `trait` keyword, followed by the trait name and a block containing method signatures.
 * 2. Implementing Traits: Types can implement traits using the `impl` keyword, providing concrete implementations for the trait's methods.
 * 3. Trait Bounds: You can use trait bounds to specify that a generic type must implement a specific trait.
 * 4. Default Implementations: Traits can provide default implementations for methods, which can be overridden by implementing types.
 * 5. Deriving Traits: Rust provides a way to automatically implement certain traits for your types using the `#[derive]` attribute.    
 * 6. Operator Overloading: Traits can be used to overload operators by implementing the corresponding trait for your type.
 * 7. Trait Objects: You can create trait objects to enable dynamic dispatch, allowing you to work with different types that implement the same trait at runtime.   
 * Example:- The following code demonstrates how to define and implement a trait in Rust.
 */
struct Circle {
    radius: f64,
}
trait Area {
    fn area(&self) -> f64;
}
impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

pub fn traits_example() {
    let circle = Circle { radius: 5.0 };
    println!("Circle area: {}", circle.area());
}
