#[derive(Debug)]
struct Rectangle {
    width: i32,
    height: i32,
}
impl Rectangle {
    // associated function - when itself isn't called
    fn square(length: i32) -> Self {
        Self {
            width: length,
            height: length,
        }
    }
    fn area(&self) -> i32 {
        self.width * self.height
    }

    fn canFit(&self, rec2: &Rectangle) -> bool {
        self.width > rec2.width && self.height > rec2.height
    }
}

fn main() {
    let Rec1 = Rectangle {
        width: 10,
        height: 20,
    };

    println!("{:?}", Rec1);
    println!("The area of the rectangle is {}", Rec1.area());

    // associated functions are called using ::
    let Rec2 = Rectangle::square(10);
}
