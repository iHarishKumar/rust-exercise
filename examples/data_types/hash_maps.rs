#![allow(unused)]

use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, u32> = HashMap::new();
    scores.insert("red".to_string(), 100);
    scores.insert("blue".to_string(), 200);
    scores.insert("yellow".to_string(), 300);

    println!("{:?}", scores);

    // Get
    let red_score = scores.get("red");
    println!("red_score: {:?}", red_score);

    let yellow_score = scores.get("yellow");
    println!("yellow_score: {:?}", yellow_score);

    // Update
    let orange_score = scores.entry("orange".to_string()).or_insert(0);
    *orange_score += 100;

    println!("orange_score: {:?}", orange_score);
    println!("{:?}", scores);
}

pub fn init(address: String, amount: u32) -> HashMap<String, u32> {
  let mut new_hash_map = HashMap::new();
  new_hash_map.insert(address, amount);

  new_hash_map
}

#[test]
fn test_init() {
    let addr = "0x123".to_string();
    let map = init(addr, 100);
    assert_eq!(map.len(), 1);
    assert_eq!(map.get("0x123"), Some(100).as_ref());
}
