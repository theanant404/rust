/**
 * ===== COMPREHENSIVE GUIDE TO ITERATORS IN RUST =====
 *
 * What are Iterators?
 * - Iterators allow you to process a sequence of elements one at a time
 * - They provide a way to access each item in a collection without exposing internal structure
 * - Iterators are LAZY: No computation happens until they are consumed
 * - This enables efficient memory usage and performance
 *
 * Three Types of Iterators:
 * 1. iter()      - Borrows items immutably (&T)
 * 2. iter_mut()  - Borrows items mutably (&mut T)
 * 3. into_iter() - Takes ownership (T) - consumes the collection
 *
 * Two Main Categories of Iterator Methods:
 * 1. Adaptors: Transform an iterator into another iterator (lazy)
 *    Examples: map(), filter(), take(), skip(), zip(), chain()
 * 2. Consumers: Consume the iterator and return a final result (eager)
 *    Examples: collect(), sum(), fold(), for_each(), find(), any(), all()
 */

// ===== 1. BASIC ITERATOR CREATION =====
pub fn basic_iterator_creation() {
    println!("\n=== BASIC ITERATOR CREATION ===\n");

    let numbers = vec![1, 2, 3, 4, 5];

    // Creating an iterator - doesn't consume the collection
    let iter = numbers.iter();
    println!("Iterator created: {:?}", iter);

    // The vector is still usable because iter() only borrows it
    println!("Original vector: {:?}", numbers);
}

// ===== 2. THE THREE TYPES OF ITERATORS =====
pub fn three_types_of_iterators() {
    println!("\n=== THREE TYPES OF ITERATORS ===\n");

    let mut numbers = vec![1, 2, 3];

    // 1. iter() - Immutable borrow (&T)
    println!("--- iter() - Immutable Borrow ---");
    for num in numbers.iter() {
        println!("Value: {}", num);
    }
    println!("After iter(): numbers = {:?}", numbers); // Still available

    // 2. iter_mut() - Mutable borrow (&mut T)
    println!("\n--- iter_mut() - Mutable Borrow ---");
    for num in numbers.iter_mut() {
        *num *= 2; // Modify the value
    }
    println!("After iter_mut(): numbers = {:?}", numbers);

    // 3. into_iter() - Takes ownership (T)
    println!("\n--- into_iter() - Ownership ---");
    let items = vec!["a", "b", "c"];
    for item in items.into_iter() {
        println!("Item: {}", item);
    }
    // println!("After into_iter(): items = {:?}", items); // ERROR: items no longer available
}

// ===== 3. LAZY EVALUATION =====
pub fn lazy_evaluation() {
    println!("\n=== LAZY EVALUATION ===\n");

    let numbers = vec![1, 2, 3, 4, 5];

    // This line creates an iterator but doesn't execute the computation
    let _iter = numbers.iter().map(|x| {
        println!("Mapping: {}", x);
        x * 2
    });
    println!("Iterator created but not consumed yet\n");

    // Only when we consume it, the computation happens
    println!("Now consuming the iterator:");
    let _doubled: Vec<i32> = numbers
        .iter()
        .map(|x| {
            println!("Mapping: {}", x);
            x * 2
        })
        .collect();
}

// ===== 4. ITERATOR ADAPTORS (Transformations) =====
pub fn iterator_adaptors() {
    println!("\n=== ITERATOR ADAPTORS ===\n");

    let numbers = vec![1, 2, 3, 4, 5];

    // --- map() ---
    println!("--- map() - Transform each element ---");
    let squared: Vec<i32> = numbers.iter().map(|x| x * x).collect();
    println!("Original: {:?}", numbers);
    println!("Squared: {:?}", squared);

    // --- filter() ---
    println!("\n--- filter() - Keep elements matching condition ---");
    let evens: Vec<i32> = numbers.iter().cloned().filter(|x| x % 2 == 0).collect();
    println!("Even numbers: {:?}", evens);

    // --- take() ---
    println!("\n--- take() - Take first N elements ---");
    let first_three: Vec<i32> = numbers.iter().take(3).cloned().collect();
    println!("First 3 elements: {:?}", first_three);

    // --- skip() ---
    println!("\n--- skip() - Skip first N elements ---");
    let skip_two: Vec<i32> = numbers.iter().skip(2).cloned().collect();
    println!("Skip first 2: {:?}", skip_two);

    // --- enumerate() ---
    println!("\n--- enumerate() - Get index with element ---");
    for (index, value) in numbers.iter().enumerate() {
        println!("Index: {}, Value: {}", index, value);
    }

    // --- Chaining adaptors ---
    println!("\n--- Chaining Multiple Adaptors ---");
    let result: Vec<i32> = numbers
        .iter()
        .cloned()
        .filter(|x| x % 2 == 0) // Keep evens
        .map(|x| x * 2) // Double them
        .take(2) // Take first 2
        .collect();
    println!("Filter (evens) -> Map (*2) -> Take (2): {:?}", result);

    // --- zip() ---
    println!("\n--- zip() - Combine two iterators ---");
    let letters = vec!['a', 'b', 'c'];
    let combined: Vec<(i32, char)> = numbers
        .iter()
        .cloned()
        .zip(letters.iter().cloned())
        .collect();
    println!("Numbers zipped with letters: {:?}", combined);

    // --- chain() ---
    println!("\n--- chain() - Combine two iterators sequentially ---");
    let vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    let chained: Vec<i32> = vec1.iter().cloned().chain(vec2.iter().cloned()).collect();
    println!("Chained vectors: {:?}", chained);
}

// ===== 5. CONSUMING METHODS =====
pub fn consuming_methods() {
    println!("\n=== CONSUMING METHODS ===\n");

    let numbers = vec![1, 2, 3, 4, 5];

    // --- sum() ---
    println!("--- sum() - Add all elements ---");
    let total: i32 = numbers.iter().sum();
    println!("Sum: {}", total);

    // --- count() ---
    println!("\n--- count() - Count elements ---");
    let count = numbers.iter().count();
    println!("Count: {}", count);

    // --- fold() ---
    println!("\n--- fold() - Accumulate a value ---");
    let sum_with_fold = numbers.iter().fold(0, |acc, x| acc + x);
    println!("Sum using fold: {}", sum_with_fold);

    let product = numbers.iter().fold(1, |acc, x| acc * x);
    println!("Product using fold: {}", product);

    // --- for_each() ---
    println!("\n--- for_each() - Execute closure for each element ---");
    numbers.iter().for_each(|x| println!("Processing: {}", x));

    // --- find() ---
    println!("\n--- find() - Find first matching element ---");
    let found = numbers.iter().find(|x| *x > &3);
    println!("First number > 3: {:?}", found);

    // --- any() and all() ---
    println!("\n--- any() and all() - Check conditions ---");
    let has_even = numbers.iter().any(|x| x % 2 == 0);
    println!("Has even number: {}", has_even);

    let all_positive = numbers.iter().all(|x| x > &&0);
    println!("All positive: {}", all_positive);

    // --- collect() ---
    println!("\n--- collect() - Collect into a collection ---");
    let even_numbers: Vec<i32> = numbers.iter().cloned().filter(|x| x % 2 == 0).collect();
    println!("Collected evens: {:?}", even_numbers);
}

// ===== 6. CREATING CUSTOM ITERATORS =====
pub fn custom_iterators() {
    println!("\n=== CUSTOM ITERATORS ===\n");

    // Create a custom counter iterator
    struct Counter {
        count: u32,
        max: u32,
    }

    impl Counter {
        fn new(max: u32) -> Counter {
            Counter { count: 0, max }
        }
    }

    // Implement the Iterator trait
    impl Iterator for Counter {
        type Item = u32;

        fn next(&mut self) -> Option<Self::Item> {
            if self.count < self.max {
                self.count += 1;
                Some(self.count)
            } else {
                None
            }
        }
    }

    println!("--- Custom Counter Iterator ---");
    let counter = Counter::new(5);
    for num in counter {
        println!("Count: {}", num);
    }

    println!("\n--- Using Iterator Adaptors on Custom Iterator ---");
    let counter = Counter::new(5);
    let doubled: Vec<u32> = counter.map(|x| x * 2).collect();
    println!("Doubled counts: {:?}", doubled);
}

// ===== 7. PRACTICAL EXAMPLES =====
pub fn practical_examples() {
    println!("\n=== PRACTICAL EXAMPLES ===\n");

    // Example 1: Process student scores
    println!("--- Example 1: Student Grades ---");
    let scores = vec![45, 67, 89, 92, 56, 78];

    let passed: Vec<i32> = scores
        .iter()
        .filter(|&score| score >= &60)
        .cloned()
        .collect();
    println!("Passing scores (>=60): {:?}", passed);

    let average: f64 = scores.iter().sum::<i32>() as f64 / scores.len() as f64;
    println!("Average score: {:.2}", average);

    // Example 2: Data transformation
    println!("\n--- Example 2: Price Calculation ---");
    let prices = vec![100, 200, 300, 150];
    let with_tax: Vec<f64> = prices
        .iter()
        .map(|price| *price as f64 * 1.10) // 10% tax
        .collect();
    println!("Prices with 10% tax: {:?}", with_tax);

    // Example 3: Word length analysis
    println!("\n--- Example 3: Word Analysis ---");
    let words = vec!["hello", "world", "rust", "programming"];

    let long_words: Vec<&str> = words
        .iter()
        .filter(|word| word.len() > 4)
        .cloned()
        .collect();
    println!("Words longer than 4 chars: {:?}", long_words);

    let word_lengths: Vec<(String, usize)> = words
        .iter()
        .map(|word| (word.to_string(), word.len()))
        .collect();
    println!("Words with lengths: {:?}", word_lengths);
}

// ===== MAIN FUNCTION THAT CALLS ALL EXAMPLES =====
pub fn iterator_examples() {
    basic_iterator_creation();
    three_types_of_iterators();
    lazy_evaluation();
    iterator_adaptors();
    consuming_methods();
    custom_iterators();
    practical_examples();
}
