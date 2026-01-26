use rand::Rng;
use std::io;

pub fn game() {
    const List_of_fruits: [&str; 5] = ["Apple", "Banana", "Cherry", "Grape", "Elderberry"];
    let random_index = rand::thread_rng().gen_range(0..List_of_fruits.len());
    let secret_fruit = List_of_fruits[random_index];

    println!("Welcome to the Guessing Game! :)");
    println!("Your Game is Starting Now...");
    println!("Guess a fruit from the following list:");
    for fruit in List_of_fruits.iter() {
        println!("- {}", fruit);
    }

    loop {
        let random_index = rand::thread_rng().gen_range(0..List_of_fruits.len());
        let secret_fruit = List_of_fruits[random_index];
        println!("\nPlease enter your guess:");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess = guess.trim();

        if guess.eq_ignore_ascii_case(secret_fruit) {
            println!("🎉 Correct! The fruit was: {}", secret_fruit);
            break;
        } else {
            println!("Selected fruit: {}", secret_fruit);
            println!("❌ Wrong! Try again.");
        }
    }
}
