enum IP_Address {
    V4(String),
    V5(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body
    }
}

enum Option<T> {
    None,
    Some(T),
}

fn main() {
    println!("Hello, world!");

    let home = IP_Address::V4(String::from("127.0.0.1"));
}
