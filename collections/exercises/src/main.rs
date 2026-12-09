use std::collections::HashMap;
fn getModeMedian(mut vec: Vec<i32>) -> (f64, i32) {
    vec.sort();

    let len = vec.len();

    // if-as-an-expression so median is created once
    let median = if len % 2 == 0 {
        (vec[len / 2 - 1] + vec[len / 2]) as f64 / 2.0
    } else {
        vec[len / 2] as f64
    };

    let mut hash = HashMap::new();

    for i in &vec {
        let count = hash.entry(*i).or_insert(0);
        *count += 1;
    }

    let mut highest = -1;
    let mut mode = 0;

    for (key, value) in hash {
        if value > highest {
            highest = value;
            mode = key;
        }
    }

    (median, mode)
}
fn main() {
    let (median, mode) = getModeMedian(vec![1, 2, 3, 4, 5]);
    println!("{median}, {mode}");

    println!("Hello, world!");
}
