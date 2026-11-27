fn main() {
    /* Rust shadowing in action */
    let x = 1;

    let x = x + 1;
    {
        let x = x * 2;
        println!("X is {x}");
    }

    println!("X is {x}");
}
