#![allow(unused)]
use std::cmp::PartialOrd;

// Trait Bound
// PartialOrd works for all types that implement PartialOrd
fn max<T: PartialOrd>(x: T, y: T) -> T {
    if x >= y { x } else { y }
}

trait A {}
trait B {}
trait C {}

impl A for u32 {}
impl B for u32 {}
impl B for f32 {}
impl C for i32 {}

fn a<T: A>(x: T) {}

fn ab<T: A + B>(x: T) {}

// fn w<T: A + B, U: B + C>(x: T, y: U) {} OR as below
fn w<T, U>(x: T, y: U)
where
    T: A + B,
    U: B + C,
{
}

fn main() {
    let u: u32 = 1;
    let i: i32 = 1;
    let f: f32 = 0.0;
    a(u);
    // a(i); -> This line won't compile because `a` doesn't accept i32 because of trait bound for A which is of only u32
    ab(u);
    // ab(i); -> This line won't compile because `ab` doesn't accept i32 because of trait bound for A and B which is of only u32
    // ab(f); -> This line won't compile because `ab` doesn't accept f32 because of trait bound for B but not A because A doesn't implement f32
}

pub fn min<T: PartialOrd>(x: T, y: T) -> T {
    if x <= y { x } else { y }
}

pub fn zip<T: Copy, U: Copy>(a: Vec<T>, b: Vec<U>) -> Vec<(T, U)> {
    let mut v = vec![];
    let len = min(a.len(), b.len());

    for i in 0..len {
        v.push((a[i], b[i]));
    }
    v
}

#[test]
fn test_min() {
    assert_eq!(min(1u32, 2u32), 1u32);
    assert_eq!(min(0i32, -1i32), -1i32);
    assert_eq!(min(0.0, 3.0), 0.0);
    assert_eq!(min('a', 'b'), 'a');
}

#[test]
fn test_zip() {
    let a: Vec<u32> = vec![1, 2, 3];
    let b: Vec<i32> = vec![-2, -1, 0, 1, 2];
    assert_eq!(zip(a, b), vec![(1, -2), (2, -1), (3, 0)]);

    let a: Vec<u32> = vec![1, 2, 3, 4];
    let b: Vec<&str> = vec!["a", "b", "c"];
    assert_eq!(zip(a, b), vec![(1, "a"), (2, "b"), (3, "c")]);
}
