mod guess;
fn main() {
    use crate::guess::Guess;
    let val = Guess::new(15);

    println!("The value is {}", val.value());
}
