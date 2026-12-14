use std::{fs::File, io, io::ErrorKind, io::Read};

fn main() {
    let file_result = File::open("hello_file"); // return type is Result<T,E>

    let hello_file = match file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello_file") {
                Ok(fc) => fc,
                Err(err) => panic!("Error was {err:?}"),
            },
            _ => {
                panic!("Problem opening file")
            }
        },
    };
    let file_result = File::open("hello_file").unwrap(); // auto-panics if Err
    let file_result = File::open("hello_file").expect("error message"); // rovide custom error message
}

fn read_file() -> Result<String, io::Error> {
    let mut file = File::open("hello_file");
    let mut username = String::new();
    file.read_to_string(&mut username)?;

    // can be further shortened to
    // File::open("hello_file")?file.read_to_string(&mut username)?;
    Ok(username)
}
