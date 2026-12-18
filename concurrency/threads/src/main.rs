use std::thread;
use std::time::Duration;

fn main() {
    // returns JoinHandle
    let t1 = thread::spawn(|| {
        for i in 0..100 {
            println!("The number is {} from the secondary thread", i);
            thread::sleep(Duration::from_secs(1));
        }
    });

    for i in 0..100 {
        println!("The number is {} from the main thread", i);
        thread::sleep(Duration::from_secs(1));
    }

    // we call join because the main thread can finish first
    // when called it waits until its thread finishes
    t1.join().unwrap();
}
