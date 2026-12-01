fn main() {
    println!("Hello, world!");
}

// 1. Violation of data outliving all references

fn returnReference() -> &String {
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
    arr[0]
}

// Can be fixed by:
// Creating a mut clone
// (DO NOT)

// 3. Aliasing and mutating a data structure

fn addLargest(arr: &mut Vec<String>, src: &[String]){
    // Downgrades arr to immutable reference, which removes W perm
    let largest: &String = arr.iter().max_by_key(|s| s.len()).unwrap();

    for s in src {
        if s.len() > largest.len() {
            arr.push(s.clone());
        }
    }
    
}

// Can be fixed by:
// Shortening lifetime of borrows so on arr not to overlap with mutation
// Just get the length instead -> largest: usize

// 4. Copying vs moving out of a collection

fn copyormove(str: &String, int: &i32){
    let int_ref = *int; // copy
    let str_ref = *str; // move
}

// Can be fixed by:
// Taking an immutable reference
// Making clone of data

// 5. Mutating different tuple fields

fn get(tup: &(String, String)) -> &String {
    &tup.0
}

fn fake_main(){
    let mut tup = (
        String::from("John"),
        String::from("Max")
    );

    let first = get(&tup);
    // get removed perms from both John and Max
    first.push_str("123");
}

// Can be fixed by:
// Deferring borrow checking to runtime with cells

// 6. Mutating different array element

fn arr_mutate(){
    let mut arr = [1, 2, 3];

    let first = &mut arr[0];

    // Not allowed a[_] perms are removed on mut access
    let y = &arr[1];
}
