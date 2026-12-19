// returns overlap of params lifetimes
fn longestString<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

// specifying lifetime parameters depend on whats returned
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    x
}

// we're allowed to have references in structs but only with lifetimes
// guarntee that instance of importantExcerpt can't outlive reference it
// holds in its field
struct importantExcerpt<'a> {
    part: &'a str,
}

// third lifetime elision rule
impl<'a> importantExcerpt<'a> {
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

fn main() {
    let a = String::from("hi");
    let longest;
    {
        // compiler only sees fn signature
        // it doesn't know if the ref thats being output will be to a or b
        // UNLESS a lifeline is specified

        // here it rets 'a meaning overlap of lifetime of inputs
        // since holders must always outlive references, this means
        // the lifetime of the holder must always outlast its ref's
        // hence the error

        let longer = String::from("i am longer");
        longest = longestString(&a, &longer);
    }
    println!("longer: {}", longest);
}
