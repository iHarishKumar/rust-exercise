// Constants - This is immutable
const NUM: u32 = 1;

fn main() {
    // Variables
    // - Immutable by default
    // - Use mut keyword to make it mutable
    let mut x = 1;
    x += 1;

    // Type inference
    // Default is i32
    let y: i32 = -1;
    let z = -1;

    // Shadowing
    let x: i32 = 1;
    let x: i32 = 2;
    let x: bool = true;

    // If not sure about the type, can ask the compiler to figure out the type
    let x: _ = 1234;

    // println!
    let x = 1;
    println!("x is: {}", x);
    // Inline
    println!("x is {x}");
    // Positional arguments
    println!("{0} + {0} = {1}", x,x + x);

    // Debug
    println!("DEBUG x: {:?}", x);
    println!("DEBUG x: {:#?}", x)
}
