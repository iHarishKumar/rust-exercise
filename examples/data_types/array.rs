#![allow(unused)]

pub fn zeros() -> [u32; 100] {
    [0; 100]
}

pub fn first_3(s: &[u32]) -> &[u32] {
    &s[..3]
}

pub fn last_3(s: &[u32]) -> &[u32] {
    &s[7..]
}

pub fn middle_4(s: &[u32]) -> &[u32] {
    &s[3..7]
}

// Array - collection of elements with length known at compile time
// Slice - collection of elements with length not known at compile time
fn main() {
  // Array
  let arr = [1, 2, 3];
  println!("{}", arr[0]);

  // Write
  let mut arr: [u32; 3] = [1, 2, 3];
  arr[0] = 4;
  println!("{}", arr[0]);

  let arr: [u32; 10] = [0; 10];
  println!("{:?}", arr);
  // Slice
  let nums:[i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

  // fetch first 5
  let s: &[i32] = &nums[..5];
  println!("first 5: {:?}", s);

  // fetch last 4
  let s: &[i32] = &nums[6..];
  println!("last 4: {:?}", s);

  // middle 4
  let s: &[i32] = &nums[3..7];
  println!("mid 4: {:?}", s);
}