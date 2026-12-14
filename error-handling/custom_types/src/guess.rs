pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Self {
        if value < 1 || value > 100 {
            panic!("Value is outside of range");
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}
