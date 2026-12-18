use ::std::sync::{Arc, Mutex};
use ::std::thread;

fn main() {
    let m = Mutex::new(5);
    {
        // try to acquire lock
        let mut num = m.lock().unwrap();
        *num = 6;

        // has drop implementation (release lock when out of scope)
    }

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 1..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut count = counter.lock().unwrap();

            *count += 1;
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
