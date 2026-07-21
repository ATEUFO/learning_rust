mod password_gen;

use crate::password_gen::password_gen;
fn main() {
    // call of the password_gen function from the passwordGen.rs file
    let password: String = password_gen();
    println!("Generated password: {}", password);
}
