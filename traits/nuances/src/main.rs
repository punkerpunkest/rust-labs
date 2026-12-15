// Trait definition - a way to group methods to define a set
// of behaviors that accomplish a purpose

pub trait Summary {
    fn summarize_author(&self) -> String;

    // default implementations can call other methods in same trait
    fn summarize(&self) -> String {
        format!("Read more from {}", self.summarize_author())
    }
}

// Compiler will enforce that any type implementing this trait will
// implement the methods listed inside

// This adds default behavior to a trait that we can later override
// note though that once overriden it can't be referred to again

pub trait Comment {
    fn comment(&self) -> String {
        String::from("(and more!)")
    }
}
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}
impl Comment for NewsArticle {}

impl Summary for NewsArticle {
    // String can be replaced by impl Summary to return
    // type that implements Summary trait (only one type can be ret)
    fn summarize_author(&self) -> String {
        format!("{} who came from {}", self.author, self.location)
    }
}

// implmenting trait as parameter
// syntax sugar for notify<T: Summary>(item: &T) - trait bound
// multiple params: notify<T: Summary>(item1: &T, item2: &T)
// multiple traits: notify(item: &(impl Summary + Comment))
// or -> notify<T: Summary + Comment>(item: &T)

pub fn notify(item: &impl Summary) {
    println!("Item's summary is {}", item.summarize());
}

// using the where clause to make trait bounds clearer
pub fn double_review<T, U>(item1: &T, item2: &U)
where
    T: Summary + Comment,
    U: Summary,
{
}

fn main() {
    let daily = NewsArticle {
        headline: String::from("A"),
        location: String::from("A"),
        author: String::from("A"),
        content: String::from("A"),
    };

    println!("{}", daily.summarize());
}
