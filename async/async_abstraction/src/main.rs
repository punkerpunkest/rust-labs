// building a helper thats bounds future by time limit
// if the limit elapses get an error

use std::time::Duration;
use trpl;
use trpl::Either;

// fn signature -> ok carries whatever the future produces, err carries duration
async fn timeout<T: Future>(fut: T, dur: Duration) -> Result<T::Output, Duration> {
    /* notes:
    im thinking of running the future
    since its cooperative i cant enforce the dur
    unless theres a kind of interrupt though

    hint1: I can use trpl::sleep to make a fut from the dur
    we can combine this with select */

    let fut_dur = trpl::sleep(dur);
    match trpl::select(fut, fut_dur).await {
        Either::Left(first) => Ok(first), // which arg won the race?
        Either::Right(_) => Err(dur),     // the sleep returns a ()
    }
}
fn main() {
    println!("Hello, world!");
}
