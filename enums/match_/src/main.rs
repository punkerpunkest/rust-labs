#[derive(Debug)] // generate printing code for type
enum State {
    Alabama,
    Alaska,
}
enum Coin {
    Penny,
    Dime,
    Quarter(State),
}

fn getValue(coin: Coin) -> i32 {
    match coin {
        Coin::Penny => 1,
        Coin::Dime => 5,
        Coin::Quarter(state) => {
            println!("State is {state:?}");
            25
        }
    }
}
fn main() {
    println!("Hello, world!");
}
