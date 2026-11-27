// obtain user input and print result as output
use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("Guess the number!");

    loop {
        println!("Please input your guess: ");

        /* use let to create a variable (immutable)
        :: syntax indicates that new is an associated function */

        let mut guess = String::new();
        /* cargo doc --open will build documentation provided by all dependencies */
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        /* strong type inference needs types to match
        trim method eliminates \n and whitespace
        both read_line and parse return Result types which can be Ok and Err */

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, //_ is a catch all value
        };

        println!("Secret number is {secret_number}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => println!("Correct!"),
            Ordering::Greater => {
                println!("Too high!");
                break;
            }
        }

        println!("You guessed: {guess}");
    }
}
