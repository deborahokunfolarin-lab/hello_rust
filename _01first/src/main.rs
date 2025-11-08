fn main() {
    // Let's learn primitive data types
    let x: i32 = -42;
    let y: u64 = 100;
    println!("Signed Integer: {}", x); // signed and unsigned
    println!("Unsigned Integer: {}", y);

    let e: i32 = 2147483647;
    let i: i64 = 9223372036854775807;
    println!("Maximum value of i32: {}", e);
    println!("Maximum value of i64: {}", i);

    let pi: f64 = 3.14; // we have only 2 types in Rust: f32 and f64
    println!("Value of pi: {}", pi);

    let is_snowing: bool = true; // boolean expression: only true or false
    println!("Is it snowing? {}", is_snowing);

    let letter: char = 'a'; // character datatype
    println!("First letter of the alphabet: {}", letter);

    // Compound data types
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // array
    println!("Number Array: {:?}", numbers);

    let fruits: [&str; 3] = ["Apples", "Bananas", "Oranges"];
    println!("Fruits Array: {:?}", fruits);
    println!("Fruits Array: {}", fruits[0]);
    println!("Fruits Array: {}", fruits[1]);
    println!("Fruits Array: {}", fruits[2]);

    let human = ("Alice", 30.to_string(), false);
    println!("Human Tuple: {:?}", human);

    let my_mix_tuple = ("Kratos", 23, true, [1, 2, 3, 4, 5]);
    println!("My Mix Tuple: {:?}", my_mix_tuple);

    let number_slices: &[i32] = &[1, 2, 3, 4, 5];
    println!("Number Slices: {:?}", number_slices);

    let animal_slices: &[&str] = &["Lion", "Elephant", "Crocodile"];
    println!("Animal Slices: {:?}", animal_slices);
}