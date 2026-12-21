pub trait Draw {
    fn draw(&self);
}

pub struct Screen {
    pub shapes: Vec<Box<dyn Draw>>,
}

pub struct Button {
    pub width: u32,
    pub height: u32,
    pub label: String,
}

pub struct SelectBox {
    width: u32,
    height: u32,
    options: Vec<String>,
}
impl Screen {
    pub fn run(&self) {
        for shape in self.shapes.iter() {
            shape.draw();
        }
    }
}

fn main() {
    // Since T is not a trait object we just need to
    // know the type of a single element to infer

    let v = vec![];
    let components = vec![
        // compiler works out type from element
        // doesn't know we need Vec<Box<dyn Draw>>
        Box::new(SelectBox { /* .. */ }),
        Box::new(Button { /* .. */ }),
    ];
    let screen = Screen { components };
    screen.run();
}
