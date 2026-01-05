#![allow(unused)]

fn main() {
    let x = Some(10);
    let v = match x {
        Some(x) => x,
        None => panic!("no value"),
    };

    // Unwraps the inner value. Panics if None
    let i = x.unwrap();
    println!("i: {i}");

    let x: Result<i32, String> = Ok(3);
    let v = match x {
        Ok(val) => val,
        Err(err) => panic!("err: {}", err),
    };

    let i = x.unwrap();
    println!("res: {i}");

    let x: Result<i32, String> = Err("Something unexpected happened".to_string());
    x.expect("The value not found");
}

pub fn parse_and_add(a: &str, b: &str) -> u32 {
    let a: u32 = a.parse().expect("Failed to parse variable");
    let b: u32 = b.parse().expect("Failed to parse variable");
    a + b
}

pub fn unwrap_and_add(x: Option<u32>, y: Option<u32>) -> u32 {
    let x = x.unwrap();
    let y = y.unwrap();
    x + y
}

#[test]
fn test_parse_and_add() {
    assert_eq!(parse_and_add("1", "2"), 3);
}

#[test]
#[should_panic(expected = "Failed to parse variable")]
fn test_parse_and_add_panic_1() {
    parse_and_add("a", "2");
}

#[test]
#[should_panic(expected = "Failed to parse variable")]
fn test_parse_and_add_panic_2() {
    parse_and_add("1", "b");
}

#[test]
fn test_unwrap_and_add() {
    let x = Some(1);
    let y = Some(2);
    assert_eq!(unwrap_and_add(x, y), 3);
}
