pub trait Iterator {
    // implementing this trait requires defining an Item type
    // this is used as return type of next method

    type Item;

    fn next(&mut self) -> Option<Self::Item>;
}
fn main() {
    let v = vec![1, 2, 3];

    // needs to be mut, iter changes
    // "consuming" means using up the iterator

    let mut iter = v.iter();

    // consuming adapter - fully uses up the iterator
    // takes ownership of it
    let total: i32 = iter.sum();

    let mut iter2 = v.iter();

    // iterator adapter takes the old iter and the closure and turns
    // it into a new iterator, calling next() now pulls one item from the inner
    // and returns the closure's result
    // collect is a consuming adapter which calls next() until the end and
    // returns a final value (collection), needs type annotation

    let v2: Vec<_> = v.iter().map(|x| x + 1).collect(); // <_> compiler works out type

    println!("Hello, world!");
}
