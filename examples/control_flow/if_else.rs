#![allow(unused)]

fn main() {
    let x: i32 = 10;

    let z = if x > 0 {
        println!("x > 0");
        1
    } else if (x < 0) {
        println!("x < 0");
        -1
    } else {
        println!("x = 0");
        0
    };

    println!("z: {}", x);
}

pub fn min(x: i32, y: i32) -> i32 {
    if x < y { x } else { y }
}

pub fn max(x: i32, y: i32) -> i32 {
    if x > y { x } else { y }
}

pub fn sign(x: i32) -> i32 {
    if x >= 0 { 1 } else { -1 }
}

#[test]
fn test_min() {
    assert_eq!(min(1, 2), 1);
    assert_eq!(min(2, 1), 1);
    assert_eq!(min(2, 2), 2);
}

#[test]
fn test_max() {
    assert_eq!(max(1, 2), 2);
    assert_eq!(max(2, 1), 2);
    assert_eq!(max(2, 2), 2);
}

#[test]
fn test_sign() {
    assert_eq!(sign(10), 1);
    assert_eq!(sign(0), 1);
    assert_eq!(sign(-10), -1);
}
