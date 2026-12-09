fn main() {
    // initialize vector
    let v: Vec<i32> = Vec::new();

    let mut v = vec![1, 2, 3];

    // updating vector
    v.push(1);

    // reading - with beyond range logic
    let third = v[2];
    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // iterating over values
    for i in &v {
        // &mut v in order to be mutable
        println!("{i}");
    }
    println!("Hello, world!");

    enum Cell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        Cell::Int(3),
        Cell::Text(String::from("blue")),
        Cell::Float(2.5),
    ];

    for cell in &row {
        // forced to check which variant value is before using
        match cell {
            Cell::Int(int) => println!("int"),
            Cell::Text(str) => println!("str: {str}"),
            Cell::Float(fl) => println!("float"),
        };
    }
}
