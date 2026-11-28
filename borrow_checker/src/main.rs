fn main() {
    let mut arr: Vec<i32> = vec![1, 2, 3];
    /* arr goes from R, W, O to just R, num gets
    default perms (not W though because no mut) */

    /* this mechanism is for immutable (read-only) references
    with mutable ones (mut &arr[0]) arr loses R, W, and O */

    let num: &i32 = &arr[0];

    /* *num permissions are now R or R and O for
    immutable respectively */

    println!("The first value in arr is {num}");

    /* num is no longer used so removal of perms gets reversed */

    arr.push(4);
    /* loses all priveleges as per the pointer safety rule */
}
