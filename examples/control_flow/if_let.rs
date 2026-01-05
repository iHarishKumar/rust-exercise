#![allow(unused)]

fn main() {
  let x: Option<i32> = Some(1);


  // Using match
  match x {
    Some(x) => println!("x: {}", x),
    None => println!("x is nothing"),
  }

  let x: Option<i32> = None;
  // Using if let - Same as above
  if let Some(x) = x {
    println!("x: {}", x);
  }
}

pub fn unwrap_or_default(x: Option<u32>, v: u32) -> u32 {
  if let Some(x) = x {
    x
  } else {
    v
  }
}

#[test]
fn test_unwrap_or_default() {
    assert_eq!(unwrap_or_default(Some(1), 0), 1);
    assert_eq!(unwrap_or_default(Some(2), 0), 2);
    assert_eq!(unwrap_or_default(None, 0), 0);
}
