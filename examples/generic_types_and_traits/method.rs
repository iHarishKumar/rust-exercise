#![allow(unused)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

// Method is a function that is attached to the type
// Two types of function in the Method
// Static methods - Operate on the type
// Instance methods - Operate on the instance
impl Point {
    // Static method - associate function
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    // Method
    fn move_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }
}

fn main() {
    let mut p = Point { x: 0.01, y: 0.02 };
    p.move_to(1.123, 2.345);

    println!("{:?}", p);

    let mut new_p = Point::new(1.123, 2.345);
    println!("{:?}", new_p);
}

#[derive(Debug)]
struct Rectangle {
    top: u32,
    left: u32,
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            top: 0,
            left: 0,
            width,
            height,
        }
    }

    pub fn move_to(&mut self, top: u32, left: u32) {
        self.top = top;
        self.left = left;
    }
}

#[test]
fn test_new() {
    let rect = Rectangle::new(100, 200);
    assert_eq!(rect.top, 0);
    assert_eq!(rect.left, 0);
    assert_eq!(rect.width, 100);
    assert_eq!(rect.height, 200);
}

#[test]
fn test_move_to() {
    let mut rect = Rectangle::new(100, 200);
    rect.move_to(10, 20);
    assert_eq!(rect.top, 10);
    assert_eq!(rect.left, 20);
    assert_eq!(rect.width, 100);
    assert_eq!(rect.height, 200);
}

