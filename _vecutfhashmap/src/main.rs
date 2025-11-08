fn main() {
    //-----------------VECTORS---------------------------
//let _the_numbers_vec:Vec<i32> =Vec::new();   
//Macro to create a vector of numbers

/*let mut _the_numbers_vec:Vec<i32> = Vec::new();

let mut _the_numbers_vec: Vec<i32> = vec![1,2,3];

_the_numbers_vec.push(4);
_the_numbers_vec.push(5);
_the_numbers_vec.push(6);
_the_numbers_vec.push(7);
_the_numbers_vec.push(8);

println!("{:?}", _the_numbers_vec);

let _v = vec![1,2,3,4,5];*/

/*let third: &i32 = &_v[2]; //Direct indexing
println!("The third element is {third}");

let third = _v.get(2);
match third{
    Some(third) => println!("The third element is {third}"),
    None => println!("There is no third element."),

}*/

//-----------------------UTF-8-----------------------------------
//1
/*let s = "whatever".to_string();
//2
let s = String::from("whatever");
//Mutate the variable [push to it]
let mut s = String::from("foo");
s.push_str("bar");
s.push('!');

println!("the value of s = {}", s);


let salut = String::from("Salut");
let kiki = String::from("Ekaroo");

//if you want to combine strings, use the + operator

let s1 = String::from("Hello,");
let s2 = String::from("world!");
let s3 = s1 + &s2;   //note s1 has been moved here and cvan no longer be used

println!("The value of s3 = {}", s3);

//Formatting Strings
let full_message = format!("{salut} {kiki}");
println!("{full_message}");*/


//--------------------------HASHMAPS-----------------------------

use std::collections::HashMap;
let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

let team_name = String::from("Blue");
let score =  scores.get(&team_name).copied().unwrap_or(0);
for(key, value) in &scores {
    println!("{key} {value}");

}
}
