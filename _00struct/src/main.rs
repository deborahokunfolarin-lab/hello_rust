fn main() {
    //struct
    struct User{
        active: bool,
        username: String,
        email: String,
        sign_in_count: u64,
    }
let mut user1 = User{
    active: true,
    username: String::from("Your username"),
    email: String::from("username@.com"),
    sign_in_count:1,
};
user1.email = String::from("anotheremail@m.com")
println!("User email is {}", user1.email);

//Return a struct from a function
let user2 = User{
    email: String::from("anotheremail@m.com"),
    ..user1
};
//Tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
let black = Color(0,0,0);
let white = Color(225,225,225);

//unit-like struct
struct AlwaysEqual;
let subject = AlwaysEqual;

}
