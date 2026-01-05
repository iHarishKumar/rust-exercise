#![allow(unused)]

use std::i32;

// Scalar - datatypes that represent a single value
fn main() {
  // Signed integers
  // Range: -(2^(N - 1)) to (2^(N - 1)) - 1
  // Example: i8, i16, i32, i64, i128, isize
  // -2^(8-1) ~ 2^(8-1)-1
  let i0: i8 = -1;

  // -2^(16-1) ~ 2^(16-1)-1
  let i1: i16 = -1;

  // -2^(32-1) ~ 2^(32-1)-1
  let i2: i32 = -1;

  // -2^(64-1) ~ 2^(64-1)-1
  let i3: i64 = -1;

  // -2^(128-1) ~ 2^(128-1)-1
  let i4: i128 = -1;

  // Unsigned integers
  // Range: 0 to (2^N) - 1
  // Example: u8, u16, u32, u64, u128, usize
  // 0 ~ 2^(8-1)-1
  let u0: u8 = 1;

  // 0 ~ 2^(16-1)-1
  let u1: u16 = 1;

  // 0 ~ 2^(32-1)-1
  let u2: u32 = 1;

  // 0 ~ 2^(64-1)-1
  let u3: u64 = 1;

  // 0 ~ 2^(128-1)-1
  let u4: u128 = 1;

  // Depends on computer architecture
  let i5: isize = -6;
  let u5: usize = 6;

  // Floating point numbers
  let f0: f32 = 0.01;
  let f1: f64 = 0.01;

  // Boolean
  let b: bool = true;

  // Character
  let c: char = 'c';
  let e: char = '🧠';

  // Type conversion
  let i: i32 = -1;
  let u: u32 = i as u32;

  println!("{i} as u32 = {u}");

  // Min and max
  let i_max = i32::MAX;
  let u_min = u32::MIN;

  println!("i_max: {i_max}");
  println!("u_min: {u_min}");

}