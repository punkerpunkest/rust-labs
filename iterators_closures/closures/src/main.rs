fn main() {
    let have = Some(25);
    let result = have.unwrap_or_else(|| 10);

    let not_have = None;
    let result2 = not_have.unwrap_or_else(|| 10);

    println!("{}, {}", result, result2);

    let infer = |x| x;
    // the closure now infers the param and return type to be string
    let s = infer(String::from("hello"));

    // if we did m = infer(32) it would not work
}

pub struct Analyzer<F> {
    postprocess: F,
}

impl<F: Fn(i32) -> i32> Analyzer<F> {
    fn process(&self, n: i32) -> i32 {
        unimplemented!();
    }

    pub fn pipeline(&self, n: i32) -> i32 {
        let n = self.process(n);
        (self.postprocess)(n)
    }
}
// f can be any type that can be called once with no args
impl<T> Option<T> {
    pub fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        match self {
            Some(x) => x,
            None => f(),
        }
    }
}
