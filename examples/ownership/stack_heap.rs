#![allow(unused)]

// Memory - Stack & Heap
// Stack -
// Fixed size, stored on stack and known at compile time.
// Heap -
// Dynamic size, stored on heap and known at runtime.
// Slower than stack
// Memory safety is enforced by Rust's ownership and borrower rules

fn main() {
    // Stored on stack as the size is known at compile time
    let x: i32 = 1;
    let arr: [i32; 3] = [1, 2, 3];

    // Stored on heap as the size is not known at compile time as the size of the string can change
    let mut s: String = "hello".to_string();
    s += "World";

    let mut v: Vec<i32> = vec![];
    v.push(1);
    v.push(2);
    v.push(3);

    // To store static types in the heap, we can do it using Box
    let x: Box<i32> = Box::new(1i32);

}
