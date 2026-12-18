// stands for multiple producers single consumer
// how rust's std lib implements channels

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let tx2 = tx.clone();

    thread::spawn(move || {
        let val = String::from("Hi");
        tx.send(val).unwrap();

        // when sent receiver takes ownership so val can't be used again
        // threads can only send one type back
    });

    thread::spawn(move || {
        let val = String::from("Hey");
        tx2.send(val).unwrap();
    });

    // alt method is tryrecv which rets Ok if message is avail
    // and Error if it isn't, doesn't block
    for received in rx {
        println!("Got {}", received);
    }
}
