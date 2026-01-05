#![allow(unused)]

use rust_exercise::{foo, my};

fn main() {
    my::print();
    my::a::print();
    my::a::print_foo();
    let s = my::a::build(1234);
    // id: 1234, -> Cannot init private fields of a struct. Hence use the function to build the struct
}
