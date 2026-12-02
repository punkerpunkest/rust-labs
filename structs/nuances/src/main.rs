// tuple struct - used to distinctly type tuples
struct Color(i32, i32, i32);

// unit-like struct - useful when implementing traits
struct AlwaysEqual;

struct User {
    username: String,
    email: String,
    active: bool,
    signed_in_count: i32,
}

fn main() {
    println!("Hello, world!");

    let user1 = build_user(String::from("bob"), String::from("world@gmail.com"));

    // struct update syntax
    let user2 = User {
        email: String::from("hello@gmail.com"),
        ..user1
    };

    // tuple structs require naming in destructure
    let origin = Color(0, 0, 0);
    let Color(x, y, z) = origin;

    let subject = AlwaysEqual;
}

fn build_user(username: String, email: String) -> User {
    User {
        // field-init shortcut
        username,
        email,
        active: true,
        signed_in_count: 1,
    }
}
