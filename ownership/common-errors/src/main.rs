fn main() {
    println!("Hello, world!");
}

// 1. Violation of data outliving all references

fn refurnReference() -> &String {
    let str = String::from("Hi");
    &str
}

// Can be fixed by:
// Moving ownership of string out of the function
// Returning a string literal &'static str, ret "Hello World" (lives forever)
// Using reference counted pointers (Rc::clone)
// Providing a slot using a mutable reference like so:

fn returnSlot(output: mut& String) { 
   output.replace_range(.., "Hello World");
}

// 2. No permissions

fn pushNew(arr: &Vec<i32>) -> i32 {
    arr.push(32); 

}
