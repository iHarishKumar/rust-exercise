#![allow(unused)]

fn return_many() -> (u32, bool) {
  (1u32, true)
}

fn no_return() {
}

fn return_empty_tuple() -> () {}

pub fn first(t: (bool, u32, char)) -> bool {
  t.0
}
pub fn last(t: (bool, u32, char)) -> char {
  t.2
}

pub fn swap(t: (u32, u32)) -> (u32, u32) {
  (t.1, t.0)
}

// Tuple - fixed size, mixed types, known at compile time
fn main() {
  let t: (bool, char, u32) = (true, 'c', 1);
  println!("{} {} {}", t.0, t.1, t.2);
  
  // Empty tuple = uint type
  let t = ();
  
  // Nested tuple
  let nested = (true, 'c', (1u32, -2i32), ());
  println!("{} {} {} {}", nested.0, nested.1, nested.2.0, nested.2.1);
  println!("{} {} {:?}", nested.0, nested.1, nested.2);

  // Destructuring a tuple
  let (x, y, z, w ) = nested;
  println!("{} {} {:?} {:?}", x, y, z, w);

  // To ignore any values from the tuple while destructuring
  let (_, _, _, ad ) = nested;
  println!("{:?}", ad);
  
  // Function that return multiple values using a tuple
  let (x, y) = return_many();
  println!("{} {}", x, y);

  // Function calls
  let x = first((true, 1u32, 'c'));
  let y = last((true, 1u32, 'c'));
  let z = swap((1u32, 2u32)); 
  println!("{} {} {:?}", x, y, z);

}

