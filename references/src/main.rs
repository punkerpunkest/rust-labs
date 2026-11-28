fn main() {
    /* References at work, concise way to read and write without using move.
    They are non-owning pointers */

    let name1 = String::from("Alice");
    let name2 = String::from("Bob");

    greet(&name1, &name2);

    /* Dereferencing at work, similar to C */
    let mut val: Box<i32> = Box::new(32);
    let a: i32 = *val;
    *val += 1;

    let r: &Box<i32> = &val;
    let b: i32 = **r;

    println!("Print {val} and {b}");

    let mut v: Vec<i32> = vec![1, 2, 3];
    /* if you push when above capacity (3) it triggers dealloc, Rust avoids
    this using the Pointer Safety Principle */
}

fn greet(name1: &String, name2: &String) {
    println!("{} {}", name1, name2);
}
