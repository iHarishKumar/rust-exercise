#![allow(unused)]

fn main() {
  // Match
  let x: i32 = 1;
  match x {
    1 => println!("x is 1"),
    2 => println!("x is 2"),
    _ => println!("x is something else"),
  }

  // Using or operator for multiple values
  match x {
    1 | 2 => println!("x is 1/2"),
    _ => println!("x is something else"),
  }

  // Using range operator for range of values
  let x = 10;
  match x {
    i @ 1..=10 => println!("x is between 1 and 10, i: {}", i),
    _ => println!("x is something else"),
  }

  let x: Option<i32> = Some(9);
  match x {
    Some(i) => println!("x is {}", i),
    None => println!("x is nothing"),
  }

  let x: Option<i32> = None;
  match x {
    Some(i) => println!("x is {}", i),
    None => println!("x is nothing"),
  }

  let res: Result<i32, String> = Ok(9);
  match res {
    Ok(i) => println!("x is {}", i),
    Err(e) => println!("x is error"),
  }

  let res: Result<i32, String> = Err("failed".to_string());
  match res {
    Ok(i) => println!("x is {}", i),
    Err(e) => println!("x is {}", e),
  }

  // Return values from a match
  let z = match x {
    Some(x) => x,
    None => 0,
  };

  println!("z: {}", z);

  let x: Option<i32> = None;
  let z = match x {
    Some(x) => x,
    None => 0,
  };

  println!("z: {}", z);
}


pub fn num_to_string(num: u32) -> String {
  match num {
    0 => "zero".to_string(),
    1 => "one".to_string(),
    2 => "two".to_string(),
    3 => "three".to_string(),
    _ => "other".to_string(),
  }
}

pub fn unwrap_or_default(x: Option<u32>, v: u32) -> u32 {
  match x {
    Some(x) => x,
    None => v,
  }
}

#[test]
fn test_num_to_string() {
    assert_eq!(num_to_string(0), "zero");
    assert_eq!(num_to_string(1), "one");
    assert_eq!(num_to_string(2), "two");
    assert_eq!(num_to_string(3), "three");
    assert_eq!(num_to_string(4), "other");
    assert_eq!(num_to_string(5), "other");
}

#[test]
fn test_unwrap_or_default() {
    assert_eq!(unwrap_or_default(Some(1), 0), 1);
    assert_eq!(unwrap_or_default(Some(2), 0), 2);
    assert_eq!(unwrap_or_default(None, 0), 0);
}
