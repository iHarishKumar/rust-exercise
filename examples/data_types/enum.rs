#![allow(unused)]

#[derive(Debug, PartialEq)]
enum Command {
    Play,
    Stop,
    Skip(u32),
    Back(u32),
    Resize { width: u32, height: u32 },
}

fn main() {
    let cmd: Command = Command::Play;
    let cmd: Command = Command::Skip(100);
    let cmd: Command = Command::Resize {
        width: 100,
        height: 100,
    };

    println!("{:?}", cmd);

    // Comparing values in enum
    let cmd0 = Command::Play;
    let cmd1 = Command::Skip(100);
    let cmd2: Command = Command::Skip(100);

    println!("cmd0 == cmd1: {}", cmd0 == cmd1);
    println!("cmd1 == cmd2: {}", cmd1 == cmd2);

    // Option<T> = Some<T> | None
    let x: Option<i32> = Some(1);
    let x: Option<i32> = None;

    // Result<T, Error> = Ok<T> | Err<Error>
    // "100" -> 100
    let x: Result<i32, String> = Ok(1);
    // "1234zxcd" -> Err("error")
    let x: Result<i32, String> = Err("Failed to parse string into number".to_string()); 
}

#[derive(Debug, PartialEq)]
pub enum Color {
  Red,
  Green,
  Blue,
  Rgba(u8, u8, u8, f32)
}

#[test]
fn test_color() {
    assert_eq!(Color::Red, Color::Red);
    assert!(Color::Green != Color::Blue);

    // Check if it compiles
    let _ = Color::Rgba(0, 255, 0, 0.5);
}
