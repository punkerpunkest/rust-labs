fn main() {
    /* Copying it normally without Box causes main frame to
    contain 2 million elements. With Box arr becomes a pointer to
    an array inside the heap and b copies that pointer */

    let arr = Box::new([0; 1_000_000]);
    let b = arr;

    let first = String::from("John");
    let second = String::from("Fred");
    let full = add_suffix(first);
    let full2 = add_suffix(second.clone()); // we can avoid moves using .clone
    println!("Full name is {full}");
}

// Passing first into add_suffix is an ownership transfer.
// With push_str more room on the heap is needed so it asks for a new
// bigger block, copies the text across, frees the old block, then updates name
// to point at this new block. This makes first a dangling pointer.

fn add_suffix(mut name: String) -> String {
    name.push_str(" Jr.");
    name
}

/* Even if a dangling pointer isn't created, Rust's compiler still stops you from using
a variable that has its ownership transferred */
