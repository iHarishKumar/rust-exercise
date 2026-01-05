#![allow(unused)]

// String and & str(String slice)
// Use String when you need to own the data and mutability
// Use &str when you need to borrow the data i.e. for read-only or string literals
fn main() {
  let msg: String = String::from("Hello Rust");
  let msg: String = "Hello Rust".to_string();

  let length: usize = msg.len();

  // &str
  let s: &str = &msg;
  let s1: &str = &msg[0..5];

  println!("s = {}, s1 = {}", s, s1);

  let s2 = "Hello Rust";  // &str
  let x: String = s2.to_string();

  // Rust automatically converts &String to &str
  let msg: String = String::from("Hello Rust");
  print(&msg);
  print(s);

  // Append &str to String
  let mut msg: String = String::from("Hello");
  msg.push_str(" Rust"); // or msg += " Rust";
  println!("{}", msg);

  // String interpolation - format!(Macro)
    let lang = "Rust";
    let emoji = "🦀";
    let msg: String = format!("Hello {} {}", lang, emoji);
    println!("{msg}");


    // Exercises
    hello();
    greet("Rust");
    println!("{}", append("Hello".to_string()));  
}

fn print(s: &str) {
  println!("{}", s);
}

pub fn hello() -> String {
  return String::from("Hello Rust");
}

pub fn greet(name: &str) -> String {
  return format!("Hello {}", name);
}

pub fn append(mut s: String) -> String {
    s.push_str("!");
    return s;
}