use std::{thread::sleep, time::Duration};
use trpl;

fn main() {
    trpl::block_on(async {
        trpl::spawn_task(async {
            for i in 0..10 {
                println!("{i} from worker!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        });

        // will stop as soon as main async block ends
        // like threads will need join

        for i in 0..10 {
            println!("{i} from main!");
            sleep(Duration::from_millis(500));
        }

        // we don't even need spawn_task
        // async blocks resolve to futures

        let fut1 = async {
            for i in 0..10 {
                println!("{i} from ex1!");
                sleep(Duration::from_millis(500));
            }
        };

        let fut2 = async {
            for i in 0..10 {
                println!("{i} from ex2!");
                sleep(Duration::from_millis(500));
            }
        };

        // combines two futures into one future tuple
        // waits for both to finish
        // additional property of being fair (check each equally so no race)
        trpl::join(fut1, fut2).await;
    });
}
