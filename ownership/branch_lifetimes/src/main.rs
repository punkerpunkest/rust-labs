fn ascii_capitalize(v: &mut Vec<char>) {
    // v has R, W but can never be moved since the caller owns it
    let c = &v[0];

    // borrow takes W from *v and c has R O
    if c.is_ascii_lowercase() {
        let up = c.to_ascii_uppercase();
        // up reads from C (no upgrade/downgrade)
        // c loses R O and returns W to *v since last, following write is allowed
        v[0] = up;
    } else {
        println!("Already capitalized: {:?}", v);
    }
}
