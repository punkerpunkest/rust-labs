fn main() {
    let tup: (i32, f64, char) = (12, 2.0, 'x');
    /* {tup.2} doesn't work because it counts as an expression */
    println!("Second value is {}", tup.2);

    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("First value is {}", arr[0]);
}
