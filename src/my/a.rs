use super::super::foo;

pub fn print_foo() {
    foo::print();
}

pub fn print() {
    println!("Inside a nested module")
}

pub struct S {
    pub name: String,
    id: u32,
}

pub fn build(id: u32) -> S {
    S {
        id,
        name: "".to_string(),
    }
}
