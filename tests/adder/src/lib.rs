pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// private function tests can be tested directly
fn internal_adder(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)] // tells compiler to inc this module only when running cargo test
mod tests {
    use super::*; // brings everything from parent module (call add)

    #[test] // marks it_works as a test func for cargo test to find
    fn it_works() -> Result<(), String> {
        let result = add(2, 2);
        // writing tests with Result allows for use of ? which is convenient
        if result == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }

    #[test]
    #[ignore] // won't be included in test suite on default
    fn fail_test() {
        panic!("I'm failing!")
    }
}
