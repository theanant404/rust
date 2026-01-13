// Ownership examples: functions are defined outside `main` and used inside `main`.

// 1. Move semantics: ownership moves on assignment for non-Copy types.
fn move_string() {
    let s1 = String::from("hello");
    let s2 = s1; // ownership of the heap data moves to s2
    println!("s2 now owns the string: {}", s2);
    // println!("s1: {}", s1); // ERROR: s1 is no longer valid
}

// 2. Copy semantics: integers implement Copy, so assignment duplicates the value.
fn copy_scalar() {
    let x = 42;
    let y = x; // x is still usable because i32 is Copy
    println!("x = {}, y = {} (both valid)", x, y);
}

// 3. Clone heap data when you need two owners.
fn clone_string() {
    let s1 = String::from("clone me");
    let s2 = s1.clone();
    println!("s1 = '{}', s2 = '{}' (independent heaps)", s1, s2);
}

// 4. Passing ownership into a function (move occurs).
fn ownership_into_function() {
    let s = String::from("owned by caller");
    takes_ownership(s); // s is moved; no longer usable here
}

// 5. Passing Copy types into a function keeps the caller usable.
fn copy_into_function() {
    let n = 7;
    makes_copy(n); // n is Copy, still usable
    println!("n is still usable after call: {}", n);
}

// 6. Functions can return ownership.
fn function_returns_ownership() {
    let s1 = gives_ownership();
    println!("Received ownership from function: {}", s1);

    let s2 = String::from("input");
    let s3 = takes_and_returns(s2);
    println!("Ownership moved in and back out: {}", s3);
}

// 7. Immutable borrowing: allow read-only access without moving ownership.
fn immutable_borrow_demo() {
    let s = String::from("immutable borrow");
    let len = calculate_length(&s);
    println!("'{}' has length {} and is still owned by caller", s, len);
}

// 8. Mutable borrowing: exclusive access to mutate without taking ownership.
fn mutable_borrow_demo() {
    let mut s = String::from("mutable");
    change_string(&mut s);
    println!("After mutation via &mut: {}", s);
}

// 9. Borrowing rules: many immutable refs OR one mutable ref, scoped to blocks.
fn borrow_rules_scoping() {
    let mut s = String::from("rules");

    // Multiple immutable borrows are allowed simultaneously.
    let r1 = &s;
    let r2 = &s;
    println!("Two immutable borrows: '{}' and '{}'", r1, r2);

    // After immutable borrows end, we can take a mutable borrow in a new scope.
    {
        let r3 = &mut s;
        r3.push_str(" updated");
        println!("Mutable borrow in inner scope: {}", r3);
    }

    // Now immutable borrow again is fine.
    let r4 = &s;
    println!("Immutable borrow after mutation: {}", r4);
}

// 10. String slices share ownership via borrowing without moving data.
fn slice_demo() {
    let phrase = String::from("hello world");
    let first = first_word(&phrase);
    let second = &phrase[6..];
    println!(
        "Whole: '{}', first word: '{}', second word: '{}'",
        phrase, first, second
    );
}

// 11. Dangling references are prevented by returning owned data instead of a reference to dropped data.
fn dangling_demo() {
    let safe = create_string_without_dangling();
    println!("Safe returned ownership: {}", safe);
}

// 12. Drop order is tied to scope; inner variables drop first.
fn scope_drop_demo() {
    let outer = String::from("outer");
    {
        let inner = String::from("inner");
        println!("Inner scope owns: {}", inner);
    } // inner is dropped here
    println!("Outer still alive after inner dropped: {}", outer);
}

// 13. Ownership with vectors: moving, borrowing, and mutating.
fn vector_move_and_borrow() {
    let v1 = vec![1, 2, 3];
    let v2 = v1; // move
    println!("v2 owns the vector: {:?}", v2);

    let mut v3 = vec![10, 20, 30];
    borrow_vector(&v3);
    modify_vector(&mut v3);
    println!("v3 after mutation through &mut: {:?}", v3);
}

// Helper functions used above
fn takes_ownership(s: String) {
    println!("took ownership: {}", s);
}

fn makes_copy(n: i32) {
    println!("got a Copy: {}", n);
}

fn gives_ownership() -> String {
    String::from("from function")
}

fn takes_and_returns(s: String) -> String {
    format!("{} -> back to caller", s)
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change_string(s: &mut String) {
    s.push_str(" borrow");
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    s
}

fn create_string_without_dangling() -> String {
    let s = String::from("safe string");
    s
}

fn borrow_vector(v: &Vec<i32>) {
    println!("Borrowed vec by &T: {:?}", v);
}

fn modify_vector(v: &mut Vec<i32>) {
    v.push(40);
    v.push(50);
}

pub fn ownership_examples() {
    println!("=== OWNERSHIP IN RUST ===\n");

    // 1. Move semantics (String)
    println!("--- 1. Move semantics (String) ---");
    move_string();

    // 2. Copy semantics (Copy types)
    println!("\n--- 2. Copy semantics (Copy types) ---");
    copy_scalar();

    // 3. Cloning heap data
    println!("\n--- 3. Cloning heap data ---");
    clone_string();

    // 4. Passing ownership into functions
    println!("\n--- 4. Passing ownership into functions ---");
    ownership_into_function();

    // 5. Passing Copy types into functions
    println!("\n--- 5. Passing Copy types into functions ---");
    copy_into_function();

    // 6. Functions returning ownership
    println!("\n--- 6. Functions returning ownership ---");
    function_returns_ownership();

    // 7. Immutable borrowing (&T)
    println!("\n--- 7. Immutable borrowing (&T) ---");
    immutable_borrow_demo();

    // 8. Mutable borrowing (&mut T)
    println!("\n--- 8. Mutable borrowing (&mut T) ---");
    mutable_borrow_demo();

    // 9. Borrowing rules and scopes
    println!("\n--- 9. Borrowing rules and scopes ---");
    borrow_rules_scoping();

    // 10. String slices (&str) and borrowing
    println!("\n--- 10. String slices (&str) ---");
    slice_demo();

    // 11. Avoiding dangling references
    println!("\n--- 11. Avoiding dangling references ---");
    dangling_demo();

    // 12. Drop order with inner scope
    println!("\n--- 12. Drop order and scope ---");
    scope_drop_demo();

    // 13. Ownership with vectors
    println!("\n--- 13. Ownership with vectors ---");
    vector_move_and_borrow();

    println!("\n=== END OF OWNERSHIP EXAMPLES ===");
}
