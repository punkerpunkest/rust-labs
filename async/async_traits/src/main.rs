use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output; // associated type - what future resolves to

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;

    // Poll is like an Option:
    // Ready(T) or Pending
    // Pending handling code doesn't loop (would be blocking)
}


let tx_fut = async move {
    // --snip--
};


// remember that Rust takes every async block as UNIQUE anon type 
// an async block doesn't have the Unpin marker trait
// the trait means - it can move in memory at any time
// state machine stores everything it needs across an await

let futures: Vec<Box<dyn Future<Output = ()>>> =
    vec![Box::new(tx1_fut), Box::new(rx_fut), Box::new(tx_fut)];

trpl::join_all(futures).await;
