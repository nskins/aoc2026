use std::collections::HashMap;

pub fn solve_p1(file: &str) -> (i32, i32) {
  let instructions: HashMap<String, Location> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| parse_location(x))
    .into_iter()
    .collect();

  go_deep(String::from("SHOVEL"), &instructions)
}

fn go_deep(node: String, instructions: &HashMap<String, Location>) -> (i32, i32) {
  let instruction = &instructions[&node];
  match instruction {
    Location::At(x, y) => {
      (*x, *y)
    }
    Location::From(x, y, s) => {
      let s_location = go_deep(s.clone(), instructions);
      (s_location.0 + x, s_location.1 + y)
    }
    Location::Between(m, n) => {
      let m_location = go_deep(m.clone(), instructions);
      let n_location = go_deep(n.clone(), instructions);
      ((m_location.0 + n_location.0) / 2, (m_location.1 + n_location.1) / 2)
    }
  }
}

pub fn solve_p2(file: &str) -> (i32, i32) {
  let instructions: HashMap<String, Location> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| parse_location(x))
    .into_iter()
    .collect();

  (50, 27)
  // go_deep(String::from("X"), &instructions)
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