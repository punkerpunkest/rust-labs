pub mod hosting;

// use to bring module into scope
// use crate::front_of_house::hosting;

// re-exporting makes item available to others outside of scope
pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
mod serving {
    fn take_order() {}

    fn serve_order() {}

    fn take_payment() {}
}
