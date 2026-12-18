use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

enum List {
    Con(Rc<RefCell<i32>>, Rc<List>), // allow for multiple owners
    Nil,
}

use crate::List::{Con, Nil};
fn main() {
    // a is wrapped because sharing needs one rc that already exists
    let val = Rc::new(RefCell::new(5));
    let a = Rc::new(Con(Rc::clone(&val), Rc::new(Nil)));

    // inc ref count

    // RefCell allows previously immutable val in rc to be
    // borrowed mutably (interior mutability)
    let b = Con(Rc::new(RefCell::new(1)), Rc::clone(&a));
    let c = Con(Rc::new(RefCell::new(2)), Rc::clone(&a));

    *val.borrow_mut() += 1;
    println!("Hello, world!");
}
