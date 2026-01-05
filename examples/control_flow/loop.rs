#![allow(unused)]

fn main() {
    let mut x = 0;
    loop {
        println!("loop: {}", x);
        x += 1;
        if (x > 10) {
            break;
        }
    }

    // While loop
    let mut i = 0;
    while i < 10 {
        println!("while: {}", i);
        i += 1;
    }

    // For loop
    for i in 0..10 {
      println!("for: {}", i);
    }

    let arr = [1,2,3,4,5];
    let n = arr.len();
    for i in 0..n {
      println!("arr: {}", arr[i]);
    }

    for i in arr {
      println!("arr: {}", i);
    }

    // Vector looping
    let v = vec![10,20,30,40,50];
    for i in v {
      println!("v: {}", i);
    }

    // Return value from a loop
    let mut x = 0;
    let z = loop {
        println!("loop: {}", x);
        x += 1;
        if (x > 10) {
            break "loop ends here";
        }
    };
    println!("z: {}", z);

}


pub fn sum(nums: Vec<i32>) -> i32 {
  let mut s = 0;
    for n in nums.iter() {
      s += n;
    }
    s
}

pub fn fill(i: u32, n: usize) -> Vec<u32> {
  let mut v = Vec::new();

  for val in 0..n {
    v.push(i);
  }

  v
}

#[test]
fn test_sum() {
    assert_eq!(sum(vec![]), 0);
    assert_eq!(sum(vec![1, 2, 3]), 6);
    assert_eq!(sum(vec![1, -1, 1, -1]), 0);
}

#[test]
fn test_fill() {
    let v = fill(0, 10);
    assert_eq!(v.len(), 10);
    for i in v {
        assert_eq!(i, 0);
    }

    let v = fill(1, 11);
    assert_eq!(v.len(), 11);
    for i in v {
        assert_eq!(i, 1);
    }
}
