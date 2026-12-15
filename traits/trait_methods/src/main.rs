use ::std::fmt::Display;

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}

// conditional methods based on traits
impl<T: Display + PartialOrd> Point<T> {
    fn cmp_display(&self) {
        if self.x > self.y {
            println!("{} is bigger than {}", self.x, self.y);
        } else {
            println!("{} is lesser or equal to {}", self.x, self.y);
        }
    }
}
fn main() {
    println!("Hello, world!");
}
