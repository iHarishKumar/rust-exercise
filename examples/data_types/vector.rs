#![allow(unused)]

fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    println!("v: {:?}", v);

    let v: Vec<i8> = vec![1, 2, 3];
    println!("v: {:?}", v);

    let v = vec![1u8, 2, 3];
    println!("v: {:?}", v);

    let v: Vec<i8> = vec![0i8; 100];
    println!("v: {:?}", v);

    // Get vector by index
    let x = v[0];
    println!("x: {}", x);

    // Get function is of type Option<T>
    // - Index valid -> returns Some<T>
    // - Index invalid -> returns None
    println!("v[1]: {:?} v[100]: {:?}", v.get(1), v.get(100));

    // Update the vector
    let mut v = vec![1, 2, 3];
    v[0] = 100;
    println!("v: {:?}", v);

    // Remove from vector
    let mut v = vec![1, 2, 3];
    // 3
    let x = v.pop();
    println!("pop: {:?} x: {:?}", v, x);

    // 2
    let x = v.pop();
    println!("pop: {:?} x: {:?}", v, x);

    // 1
    let x = v.pop();
    println!("pop: {:?} x: {:?}", v, x);

    // None
    let x = v.pop();
    println!("pop: {:?} x: {:?}", v, x);

    // Slice
    let v = vec![1,2,3,4,5,6];
    let s = &v[1..4];
    println!("slice: {:?}", s);
}


pub fn init(x: u32, y: u32, z: u32) -> Vec<u32> {
  vec![x, y, z]
}

#[test]
fn test_init() {
    let v = init(1, 2, 3);
    assert_eq!(v.len(), 3);
    assert_eq!(v.get(0), Some(1).as_ref());
    assert_eq!(v.get(1), Some(2).as_ref());
    assert_eq!(v.get(2), Some(3).as_ref());
}
