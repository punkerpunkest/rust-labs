// easy to extend
// but states are coupled to each other
// and logic is duplicate

// alt method is encoding state into the type system
// ensure that types can only progress into another
// main does a lot of shadowing
pub struct Post {
    // only an option to enforce take trick
    // comes with as_ref tradeoff
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post {
            state: Some(Box::new(Draft {})),
            content: String::new(),
        }
    }

    pub fn content(&self) -> &str {
        // as ref takes &Option<> -> Option<&>
        // after unwrap we have &Box
        // we get state via auto deref
        self.state.as_ref().unwrap().content(self)
    }

    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    pub fn request_review(&mut self) {
        // move box out with &mut
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review())
        }
    }
}

trait State {
    // taking ownership enforces Posts to only be a single state
    // this also allows for moves
    fn request_review(self: Box<Self>) -> Box<dyn State>;
}

struct Draft {}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview {})
    }
}

struct PendingReview {}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
}
