#![allow(unused)]

fn take(s: String) {
    println!("take {s}");
}

fn borrow(s: &String) {
    println!("borrow {s}");
}

// Borrow - temporarily use the value without taking ownership
// - Create a reference (either mutable or immutable)
// - Doesn't move owenrship
// - Immutable reference -> any number of read-only access to a value
// - Mutable reference -> only one read and write access to a value at a time
// - Either mutable or immutable borrow, but not both simultaneously
// - References must not outlive the value they borrow

fn main() {
    // Take ownership
    let s = String::from("hello");
    take(s);
    // s is dropped after take
    // This will not compile
    // println!("{}", s);

    // - Create a reference (either mutable or immutable)
    // Immutable borrow
    let s = String::from("hello");
    // s1, s2 and s3 all have only read-only access
    let s1 = &s;
    let s2 = &s;
    let s3 = s2;

    // Mutable borrow
    let mut s = String::from("hello");
    // s1 has only read and write access to s
    let s1 = &mut s;
    // This will not compile because the mutable reference s1 is still in scope as we are performing op on s1 in the next line i.e push_str
    // let s2 = &mut s;
    s1.push_str(" world");

    // This will compile because the s1 is out of scope i.e. s1 is not either reading or writing the value, hence this will work
    let s2 = &mut s;

    // - Either mutable or immutable borrow, but not both simultaneously
    let mut s = String::from("hello");
    // s1, s2, s3 all have only read to s
    let s1 = &s;
    let s2 = &s;
    // let s3 = &mut s;

    // THe below line doesn't compile because we have both mutable and immutable co-existing.
    println!("s1: {}", s1);
    // s3.push_str(" world");

    // - References must not outlive the value they borrow
    let s = String::from("hello");
    let s1 = &s;
    {
        let s2 = &s;
    }
    // s2 and s no longer exists outside the block
    // s1 references s
    println!("s1: {}", s1);

    let s = String::from("hello");
    borrow(&s);
    println!("s: {}", s);

    // - Doesn't move owenrship
    // - Immutable reference -> any number of read-only access to a value
    // - Mutable reference -> only one read and write access to a value at a time

    // Exercises
    // 1
    let s = String::from("Rust");
    let s1 = &s;
    let s2 = &s;

    println!("s1: {s1}");
    println!("s2: {s2}");

    // 2
    let mut s = String::from("Rust");
    let s1 = &mut s;
    // let s2 = &mut s;

    s1.push_str("!!!");
    println!("s: {s}");

    let s = String::from("Rust");
    print_len(&s);
}

// fn print_len(s: String) {
fn print_len(s: &str) {
    println!("len: {}", s.len());
}