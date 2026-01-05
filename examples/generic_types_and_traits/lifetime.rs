#![allow(unused)]

// Lifetime - every referece has a lifetime to ensure memory safety
fn longest_str<'b>(x: &'b str, y: &'b str) -> &'b str {
    if x.len() > y.len() { x } else { y }
}

fn print_refs<'a, 'b>(x: &'a str, y: &'b str) {
    println!("{} {}", x, y)
}

#[derive(Debug)]
struct Book<'a> {
  title: &'a str,
}

impl<'a> Book<'a> {
  fn edit(&mut self, new_title: &'a str) {
    self.title = new_title
  }
}

fn main() {
    let x = "Hello".to_string();
    let y = "World world".to_string();
    let z = longest_str(&x, &y);

    println!("longest {:?}", z);

    // Static lifetime - valid until end of program
    let s: &'static str = "Hello";

    // Placeholder lifetime - let Rust infer the lifetime
    let s: &'_ str = "Rust";
}
