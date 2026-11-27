fn main() {
    let mut counter = 0;

    let res = loop {
        counter = counter + 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    /* loops inside loops - disambiguated with loop labels */
    let mut tally = 0;
    'tally_up: loop {
        println!("Tally is {tally}");
        let mut remaining = 10;
        loop {
            remaining -= 1;
            if remaining == 1 {
                break; // ends only the inner loop
            }
            if tally == 2 {
                break 'tally_up; // ends both loops
            }
            println!("Remaining after deduction is {remaining}");
        }
        tally += 1;
    }

    /* standard while loop */
    while counter != 20 {
        println!("Right now counter is {counter}");
        counter += 1;
    }

    /* standard for loop */
    let arr = [1, 2, 3];
    for x in arr {
        println!("The value of x is {x}");
    }

    /* standard range for loop */
    for x in (1..4).rev() {
        println!("The value of x is {x}");
    }

    println!("The value of result is now {res}");
}
