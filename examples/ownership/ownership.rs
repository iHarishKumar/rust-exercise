#![allow(unused)]

// Ownership rules
// 1. Each value in Rust has a variable that's called its owner.
// 2. There can only be one owner at a time.
// 3. When the owner goes out of scope, the value will be dropped.

fn main() {
    // 1. Each value in Rust has a variable that's called its owner.
    // Owner of s is s
    let s = "Hello".to_string();
    // Owner of i is i
    let i = 1i32;

    // 2. There can only be one owner at a time.
    let s = "dog".to_string();
    // Owner of s is s1
    let s1 = s;
    // Owner of s is s2
    let s2 = s1;

    println!("{}", s2);
    // This will not compile
    // println!("{}", s);

    // 3. When the owner goes out of scope, the value will be dropped.
    let s = "Cat".to_string();
    if (true) {
        s;
    } // Scope of s ends here
    // This will not compile
    // println!("{}", s);

    //
    let s = "Cat".to_string();
    if (true) {
      // Owner of "Cat" is s1
        let s1 =  s;
        // s1 is dropped here
    } // Scope "Cat" ends here
    // This will not compile
    // println!("{}", s);

    // Ownership doesn't move for types that implement Copy trait
    // Owner of i is i
    let i = 1i32;
    // Owner of i1 is i1
    let i1 = i;
    // Owner of i2 is i2
    let i2 = i1;

    if (true) {
        i;
    }

    println!("{i}");
}


pub fn exercise_1() {
    let s = "rust".to_string();
    let s1 = s;
    // let s2 = s;
    println!("{s1}");
}

pub fn exercise_2() {
    let s = "rust".to_string();
    {
        let s1 = s;
        println!("{s1}");
    }
    // println!("{s}");
}

fn take(s: String) {
    println!("take {s}");
}

pub fn exercise_3() {
    let s = "rust".to_string();
    // take(s);
    println!("{s}");
    println!("{s}");
}