use std::collections::HashMap;

pub fn solve_p1(file: &str) -> (u32, u32) {
  let instructions: HashMap<String, Location> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| parse_location(x))
    .into_iter()
    .collect();

  (50, 27)
}

pub fn solve_p2(file: &str) -> (u32, u32) {
  (50, 27)
}

enum Location {
  At(i32, i32),
  From(i32, i32, String),
  Between(String, String)
}

fn parse_location(s: &str) -> (String, Location) {
  let words: Vec<String> = s
    .split_ascii_whitespace()
    .map(|x| x.to_string())
    .collect();

  if words.contains(&String::from("at")) {
    let nums: Vec<&str> = words[3].split(",").collect();
    (words[0].to_string(), Location::At(nums[0].parse().unwrap(), nums[1].parse().unwrap()))
  } else if words.contains(&String::from("from")) {
    let nums: Vec<i32> = words[2].split(",").map(|n| n.parse().unwrap()).collect();
    (words[0].to_string(), Location::From(nums[0], nums[1], words[4].clone()))
  } else {
    (words[0].to_string(), Location::Between(words[3].clone(), words[5].clone()))
  }
}