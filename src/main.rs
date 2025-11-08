//ownership
//fn main(){
//    let s1 = String:: from("RUST");
  //  let len = calculate_length(&s1);
  //  println!("Length of '{}' is {}.", s1, len);
//}
//fn calculate_length(s:&String) -> usize{
  //  s.len()
//}
//fn main(){
    //let s1 = String::from("RUST");
   // let s2 = s1;
   // println!("{}", s2);
//}
//Borrowing
//fn main(){
   // let s1 = String::from("RUST");
    //let len = calculate_length(&s1);
//  println!("Length of '{}' is {}.", s1, len);
//}
//fn  printLost(s: &String){
//    println!("{}", &s1);
//}
//fn calculate_length(s:&String) -> usize{
//    s.len()
//}
//fn main(){
   // let mut _x = 5;
    //let _r = &mut _x;
   // *_r += 1;
   // *_r -= 3;
   // println!("Value of _x : {}", _x);
   // println!("Value of _r : {}", _r);
//}
fn main(){
    let mut account = BankAccount{
        owner: "Alice".to_string(),
        balance:150.55,
    };
    account.check_balance();
    account.withdraw(45.5);
    account.check_balance();
    
    struct BankAccount {
        owner: String,
        balance: f64,
    }
    impl BankAccount{
        fn withdraw(&mut self, amount: f64){
        println!("Withdrawing {} from account owned by {}", amount, self.owner);
        self.balance -= amount;
        } 
        fn check_balance(&self){
            println!("Account owned by {} has a balance of {}", self.owner, self.balance)
        }
    }
}



