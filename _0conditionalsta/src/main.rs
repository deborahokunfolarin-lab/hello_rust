//Control Flow
fn main() {
    //If Else exressions
    /*let x = 5;
    let y = 10;
    if x > y{
        println!("x is greater than y");
    }
    else{
        println!("x is not greater than y");
    }*/
    
    /*let age: u16 = 18;
    if age >= 18{
        println! ("You can drive a car");
    } else{
        println!("You cannot drive a car");
    }*/
    //multiple conditions wit else if:
  /*   let number = 6;
    if number % 4 == 0 {
        println!("Number is divisible by 4");
    }else if number % 3 == 0 {
        println!("Number is divisible by 3");
    }else if number % 2  == 0{
        println!("Number is divisible by 2");
    }else{
        println!("Number is not divisible by 4, 3 or 2");
    } */

  //using if in a let statement
  let condition = false;
  let number = if condition {5} else{6};
  println!("Number: {number}");

}
