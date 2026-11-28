fn main() {
    println!("Hello, world!");
}

// existence of F perm as enforcement mechanism in functions
fn first(strings: &Vec<String>) -> &String {
    let s_ref = &strings[0];
    s_ref
}
