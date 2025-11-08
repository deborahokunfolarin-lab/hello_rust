fn main() {

    tell_height(182);
    human_id("Joel", 55, 182.5);

    let jx_v = {
        let price = 5;
        let qty = 10;
        price * qty
    };

    println!("Result is: {}", jx_v);

    let y = add(4, 6);
    println!("Value of y is: {}", y);

    // Calling BMI function
    let weight_kg = 70.0;
    let height_m = 1.82;
    let bmi = calculate_bmi(weight_kg, height_m);
    println!("Your BMI is: {:.2}", bmi);
}

// Hoisting – can call function anywhere in your code

fn tell_height(height: u32) {
    println!("My height is {} cm.", height);
}

fn human_id(name: &str, age: u32, height: f32) {
    println!(
        "My name is {}, I am {} years old, and my height is {} cm.",
        name, age, height
    );
}

fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn calculate_bmi(weight: f64, height: f64) -> f64 {
    weight / (height * height)}