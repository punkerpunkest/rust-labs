mod front_of_house;

mod back_of_house {
    // Since not all public, need a public associated function that constructs instance of breakfast
    pub struct Breakfast {
        pub bread: String,
        fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                bread: String::from(toast),
                fruit: String::from("Peaches"),
            }
        }
    }

    pub enum Appetizer {
        Salad,
        Drink,
    }
}
pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();

    let mut brekkie = crate::back_of_house::Breakfast::summer("Rye");

    // brekkie.fruit = String::from("apple") wouldn't work

    // when enum is public all of its variants do too
    let mut appy = back_of_house::Appetizer::Salad;
    let mut appy2 = back_of_house::Appetizer::Drink;
}
