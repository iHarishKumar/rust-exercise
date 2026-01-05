#![allow(unused)]

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivByZero,
    InvalidInput,
}

fn main() {
    // panic!("Something bad happened");

    let v = vec![1, 2, 3];
    // println!("{}", v[100]);

    let val = v.get(1);
    match val {
        Some(val) => println!("Some value"),
        None => println!("Nothing is here"),
    }

    // Result<T, Err>
    let x = 1;
    let y = 0;
    // This wil panic if division by 0.
    // let z = x / y;

    let q: Result<i32, MathError> = if y != 0 {
        Ok(x / y)
    } else {
        // Err("Division by 0".to_string())
        // OR
        Err(MathError::DivByZero)
    };

    match q {
        Ok(val) => println!("x/y = {}", val),
        Err(val) => println!("x/y is err {:#?}", val),
    }
}

pub fn div(x: u32, y: u32) -> Result<u32, MathError> {
    if y == 0 {
        Err(MathError::DivByZero)
    } else {
        Ok(x / y)
    }
}

pub fn get(v: &[u32], i: usize, default_val: u32) -> u32 {
  match v.get(i) {
    Some(val) => *val,
    None => default_val
  }
}

#[test]
fn test_div() {
    assert_eq!(div(1, 0), Err(MathError::DivByZero));
}

#[test]
fn test_get() {
    let v = vec![1, 2, 3];
    assert_eq!(get(&v, 0, 0), 1);
    assert_eq!(get(&v, 1, 0), 2);
    assert_eq!(get(&v, 2, 0), 3);
    assert_eq!(get(&v, 3, 0), 0);
}
