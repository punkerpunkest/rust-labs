// defined as "this function largest is generic over type T"
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

// with <T, U> it allows them to be different types but doesn't enforce it
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn get(&self) -> &T {
        &self.x
    }
}

// can specify for specific types
impl Point<i32> {
    fn int_only(&self) -> i32 {
        5
    }
}

fn main() {
    println!("Hello, world!");
}
