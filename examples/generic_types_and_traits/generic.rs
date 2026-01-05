#![allow(unused)]

// Option, Result, Vec
/*
The generic type T is used to represent the type of the value that is stored in the Option enum.
Also, this is already defined in Rust, so no need to do it here again
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
*/

// How to define a generic type
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Generic function
fn swap<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

// Different generic functions
fn swap_different<T, U>(a: T, b: U) -> (U, T) {
    (b, a)
}

fn main() {
    let v: Vec<u32> = vec![1u32, 2, 3];

    let p: Point<u32> = Point { x: 1, y: 2 };

    println!("{:?}", p);

    let (a, b) = swap(1, 2);
    println!("Same Type Swap: a: {}, b: {}", a, b);

    let (a, b) = swap_different(1u32, 2i32);
    println!("Diff Type Swap: a: {}, b: {}", a, b);
}

pub fn first<T, U>(t: (T, U)) -> T {
    t.0
}

pub fn last<T, U>(t: (T, U)) -> U {
    t.1
}

#[derive(Debug)]
pub struct Rectangle<T> {
    pub top: T,
    pub left: T,
    pub width: T,
    pub height: T,
}

#[test]
fn test_first() {
    assert_eq!(first(('a', false)), 'a');
    assert_eq!(first((1u32, 0i32)), 1u32);
}

#[test]
fn test_last() {
    assert_eq!(last(('a', "hello")), "hello");
    assert_eq!(last((1u32, 0i32)), 0i32);
}
