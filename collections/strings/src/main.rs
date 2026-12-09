fn main() {
    // Creating new, empty string
    let mut s = String::new();

    // Creating initial strings
    let data = "Hello";
    let s = data.to_string();

    let mut s = String::from("Hello");

    // UTF-8 encoded so can support different languages

    // Updating strings
    s.push_str(" World"); // takes string slice no ownership of param

    let s2 = String::from(" !");
    // fn add takes self (move) and &str
    s = s + &s2;

    // format macro for ease of reading

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    println!("Hello, world!");
}
