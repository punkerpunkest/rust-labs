use trpl::{Either, Html};

async fn page_title(url: &str) -> (&str, Option<String>) {
    let response_text = trpl::get(url).await.text().await;
    let title = Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html());
    (url, title)
}

// functionally equivalent / what the compiler sees
async fn page_title2(url: &str) -> impl Future<Output = Option<String>> {
    async move {
        // whole block is expression ret from fn
        let text = trpl::get(url).await.text().await;

        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}

// main not allowed to be async - needs a runtime (main is not)
fn main() {
    let args: Vec<String> = std::env::args().collect();
    // remember that async block (expression) is itself a future
    // this has benefit of allowing awaits inside the block

    trpl::block_on(async {
        let title_fut1 = page_title(&args[1]);
        let title_fut2 = page_title(&args[2]);

        let (url, maybe_title) = match trpl::select(title_fut1, title_fut2).await {
            // indicate one or the other
            Either::Left(left) => left,
            Either::Right(right) => right,
        };

        println!("{} finished first!", url);
        match maybe_title {
            Some(title) => println!("The title was {title}"),
            None => println!("The url had no title"),
        }
    });
}
