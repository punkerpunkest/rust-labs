use std::collections::HashMap;
use std::io;
fn add(name: &str, place: &str, hash: &mut HashMap<String, Vec<String>>) {
    let vref = hash.entry(place.to_string()).or_insert(Vec::new());
    vref.push(name.to_string());
}
fn get(isEveryone: bool, hash: &mut HashMap<String, Vec<String>>, place: &str) -> Vec<String> {
    let mut out = if isEveryone {
        let mut temp_vec = Vec::new();
        for (department, people) in hash {
            for person in people {
                temp_vec.push(person.clone());
            }
        }

        temp_vec
    } else {
        match hash.get(place) {
            Some(vec) => vec.clone(),
            None => Vec::new(),
        }
    };

    out.sort();
    out
}
fn companyDirectory() -> String {
    // Add [name] to [place] -> fn(name, place, hash)
    // Get everyone / in [department] -> fn(bool, hash)

    let mut out = String::new();
    let mut command = String::new();

    let mut hash = HashMap::new();

    println!("Enter a command: ");
    io::stdin()
        .read_line(&mut command)
        .expect("Failed to parse");

    let words: Vec<&str> = command.split_whitespace().collect();
    if words.len() == 2 && words[0] == "Get" && words[1] == "everyone" {
        let res: Vec<String> = get(true, &mut hash, words[1]);
        for word in &res {
            out.push_str(&(word.clone() + " "));
        }
    } else if words.len() == 4 {
        if words[0] == "Add" && words[2] == "to" {
            add(words[1], words[3], &mut hash);
            out = format!("{} was added to {}", words[1], words[3]);
        } else if words[0] == "Get" && words[1] == "everyone" && words[2] == "in" {
            let res: Vec<String> = get(false, &mut hash, words[3]);
            for word in &res {
                out.push_str(&(word.clone() + " "));
            }
        }
    }

    out.trim_end().to_string()
}
fn pigLatin(s: &mut String) -> String {
    let mut out = String::new();

    for word in s.split_whitespace() {
        let Some(c) = word.chars().next() else {
            continue;
        };

        let char_len = c.len_utf8();

        let mut new_word = String::new();
        if "aeuio".contains(c) == false {
            let add = format!("{}-{c}ay", &word[char_len..]);
            new_word.push_str(&add);
        } else {
            let add = format!("{}-hay", word);
            new_word.push_str(&add);
        }

        out.push_str(&new_word);
        out.push(' ');
    }

    out = String::from(out.trim_end());
    out
}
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

    let pigWord = pigLatin(&mut String::from("Hello yay"));
    println!("{pigWord}");

    println!("Hello, world!");
}
