#![allow(unused)]

// Struct
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Point3D(i32, i32, i32);

// Empty strcut
#[derive(Debug)]
struct Empty;

#[derive(Debug)]
pub struct Account {
    address: String,
    balance: u32,
}

// Nested struct
#[derive(Debug)]
struct Circle {
    raidus: i32,
    center: Point,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{} {} {:?}", p.x, p.y, p);

    let p3d = Point3D(1, 2, 3);
    println!("{:?}", p3d);
    println!("{} {} {}", p3d.0, p3d.1, p3d.2);

    let c = Circle {
        raidus: 1,
        center: Point { x: 12, y: 13 },
    };
    println!("{:?}", c);
    println!("{} {} {}", c.raidus, c.center.x, c.center.y);

    let empty = Empty;
    println!("{:?}", empty);

    // Shortcut
    let x = 1;
    let y = 1;
    let p = Point { x, y };
    println!("{:?}", p);

    // Copying fields
    let p0 = Point { x: 1, y: 2 };
    let p1 = Point { x: p0.x, y: p0.y };
    let p2 = Point { x: 2, ..p0 };
    println!("{:?}", p2);

    // Update
    let mut p3 = Point { x: 2, y: 3 };
    p3.x = 100;
    p3.y = 1234;
    println!("{:?}", p3);

    // Test
    let acc = new("1234".to_string());
    println!("{:?}", acc);
}

pub fn new(address: String) -> Account {
    Account {
        address,
        balance: 0,
    }
}

#[test]
fn test_account() {
    // Check if compiles
    let _ = Account {
        address: "0x123".to_string(),
        balance: 0,
    };

    let addr = "0x123".to_string();
    let account = new(addr.clone());
    assert_eq!(account.address, addr);
    assert_eq!(account.balance, 0);
}
