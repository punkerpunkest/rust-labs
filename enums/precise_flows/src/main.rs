#[derive(Debug, PartialEq)]
enum State {
    Alabama,
    Alaska,
}

enum Coin {
    Nickel,
    Dime(State),
}

fn tell_joke(coin: Coin) -> Option<String> {
    // let else to bind + take care of else
    let Coin::Dime(state) = coin else {
        return None;
    };

    if state == State::Alaska {
        Some(format!("{state:?} so funny!"))
    } else {
        Some(format!("not so funny!"))
    }
}
fn main() {
    println!("Hello, world!");

    let coin = Coin::Dime(State::Alaska);

    // if let to only match one pattern
    if let Some(joke) = tell_joke(coin) {
        println!("{joke}");
    }
}
