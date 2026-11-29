fn main() {
    another_function(5);
}
fn give_five() -> i32 {
    5
}
fn another_function(x: i32) {
    println!("X is {x}");
    println!("give_five gives {}", give_five());
}
