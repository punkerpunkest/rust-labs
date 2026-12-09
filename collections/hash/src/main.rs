use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    let team_name = String::from("Blue");
    // get returns option<&V>, copied makes it V
    // unwrap sets score to zero if no entry

    let score = scores.get(&team_name).copied().unwrap_or(0);

    // iterate over
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // add item
    // does a move for non-copy types
    scores.insert(String::from("Yellow"), 12);

    // updating hash map if key isn't present
    // entry returns a mutable reference
    scores.entry(String::from("Yellow")).or_insert(50);

    for (key, value) in &scores {
        // add 1 to each key
        let color = scores.entry(key).or_insert(0);
        *color += 1;
    }
}
