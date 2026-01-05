#![allow(unused)]

use std::collections::HashMap;

// Iterators
// - map, filter, collect
fn main() {
    let vals: Vec<u32> = vec![1, 2, 3, 4, 5];
    // iter -> iterate T
    // into iter -> iterate T
    // iter-mut -> iterate &mut T
    // for v in vals.into_iter() {
    // into_iter -> transfers ownership of the vector to the iterator
    // iter -> borrows the vector
    // iter_mut -> borrows the vector mutably
    // }

    // map -  f(x: u32) -> u32
    vals.iter().map(|v: &u32| v * 2);

    // collect
    let muls: Vec<u32> = vals.iter().map(|v: &u32| v * 2).collect();
    println!("vector: {:?}", muls);

    let vals = vec![("a", 1), ("b", 2), ("c", 3)];
    let v: Vec<(String, u32)> = vals.iter().map(|v| (v.0.to_string(), v.1 * 2)).collect();
    println!("vector: {:?}", v);

    let v: HashMap<String, u32> = vals.iter().map(|v| (v.0.to_string(), v.1 * 2)).collect();
    println!("hash map: {:?}", v);

    // chaining filter and map
    let vals: Vec<u32> = vec![1, 2, 3, 4, 5];
    let v: Vec<u32> = vals
        .iter()
        .filter(|v| **v % 2 == 0)
        .map(|v| v * 2)
        .collect();
    println!("vector.iter(): {:?}", v);

    let v: Vec<u32> = vals
        .into_iter()
        .filter(|v| v % 2 == 0)
        .map(|v| v * 2)
        .collect();
    println!("vector.into_iter(): {:?}", v);
}

pub fn filter_non_zero(v: Vec<u32>) -> Vec<u32> {
    let vals = v.iter().filter(|v| **v > 0).map(|v| *v).collect();
    vals
}

pub fn to_string(v: Vec<&str>) -> Vec<String> {
    let vals: Vec<String> = v.iter().map(|v| v.to_string()).collect();
    vals
}

pub fn to_hash_map(v: Vec<(String, u32)>) -> HashMap<String, u32> {
    let vals: HashMap<String, u32> = v.iter().map(|v| (v.0.to_string(), v.1)).collect();
    vals
}


#[test]
fn test_filter_non_zero() {
    let v = vec![0, 1, 2, 0, 3, 4, 0];
    assert_eq!(filter_non_zero(v), vec![1, 2, 3, 4]);
}

#[test]
fn test_to_string() {
    let v: Vec<String> = to_string(vec!["a", "b", "c"]);
    assert_eq!(v.len(), 3);
    assert_eq!(v[0], "a");
    assert_eq!(v[1], "b");
    assert_eq!(v[2], "c");
}

#[test]
fn test_to_hash_map() {
    let v = vec![
        ("a".to_string(), 1),
        ("b".to_string(), 2),
        ("c".to_string(), 3),
    ];
    let h: HashMap<String, u32> = to_hash_map(v);
    assert_eq!(h.len(), 3);
    assert_eq!(h.get("a"), Some(&1));
    assert_eq!(h.get("b"), Some(&2));
    assert_eq!(h.get("c"), Some(&3));
}
