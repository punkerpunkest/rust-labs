use std::ops::Deref;

// won't compile on its own, size is unknown
// unless List is wrapped with a box
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use crate::List::{Cons, Nil};

struct MyBox<T>(T);
impl<T> Deref for MyBox<T> {
    // associated type
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // -> &T works as well this just matches dec
        &self.0 // access first element of tuple struct
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        println!("Dropping!");
    }
}

fn main() {
    let b = Box::new(5);
    let b2 = MyBox(5);
    drop(b2);
    println!("Box is {}", b);

    // transfer ownership so data isn't copied
    let a = Box::new([0; 1_000_000]);
    let a_move = a;
}
