use std::collections::HashMap;
use std::collections::HashSet;

pub fn solve_p1(file: &str) -> (i32, i32) {
  let mut instructions: Vec<(String, Location)> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| parse_instruction(x))
    .into_iter()
    .flatten()
    .collect();
  {
    instructions.sort();
  }

  let map = build_map(instructions);

  let mut path = HashSet::new();
  go_deep(String::from("SHOVEL"), &map, &mut path)
}

fn go_deep(
  node: String, 
  instructions: &HashMap<String, Vec<Location>>,
  path: &mut HashSet<String>) -> (i32, i32) {
  
  path.insert(node.clone());
  let options: Vec<&String> = path.iter().collect();

  let instruction: Vec<&Location> = instructions[&node]
    .iter()
    .filter(|x| { options.iter().map(|p| { location_contains_s(p, x) }).all(|x| !x) })
    .collect();

  let ooga: Vec<(i32, i32)> = instruction
    .iter()
    .map(|i| {
      match i {
        Location::At(x, y) => {
          (*x, *y)
        }
        Location::From(x, y, s) => {
          let s_location = go_deep(s.clone(), instructions, path);
          if s_location == (i32::MAX, i32::MAX) {
            (i32::MAX, i32::MAX)
          } else {
            (s_location.0 + x, s_location.1 + y)
          }
        }
        Location::Between(m, n) => {
          let m_location = go_deep(m.clone(), instructions, path);
          let n_location = go_deep(n.clone(), instructions, path);
          if m_location == (i32::MAX, i32::MAX) || n_location == (i32::MAX, i32::MAX) {
            (i32::MAX, i32::MAX)
          } else {
            ((m_location.0 + n_location.0) / 2, (m_location.1 + n_location.1) / 2)
          }
        }
        Location::Equidistant(m, n) => {
          let m_location = go_deep(m.clone(), instructions, path);
          let n_location = go_deep(n.clone(), instructions, path);
          if m_location == (i32::MAX, i32::MAX) || n_location == (i32::MAX, i32::MAX) {
            (i32::MAX, i32::MAX)
          } else {
            let x_location = (m_location.0 - n_location.0, m_location.1 - n_location.1);
            (n_location.0 - x_location.0, n_location.1 - x_location.1)
          }
        }
    }})
    .filter(|x| x.0 != i32::MAX && x.1 != i32::MAX)
    .collect();

    if ooga.len() > 0 {
      *ooga.iter().nth(0).unwrap()
    } else {
      (i32::MAX, i32::MAX)
    }
}

fn location_contains_s(s: &String, location: &Location) -> bool {
  match location {
    Location::At(_, _) => false,
    Location::Between(a, b) => s == a || s == b,
    Location::Equidistant(a, b) => s == a || s == b,
    Location::From(_, _, a) => s == a
  }
}

pub fn solve_p2(file: &str) -> (i32, i32) {
  let mut instructions: Vec<(String, Location)> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| parse_instruction(x))
    .into_iter()
    .flatten()
    .collect();
  {
    instructions.sort();
  }

  let map = build_map(instructions);
  
  let mut path = HashSet::new();
  go_deep(String::from("X"), &map, &mut path)
}

fn build_map(instructions: Vec<(String, Location)>) -> HashMap<String, Vec<Location>> {
  let mut m = HashMap::new();
  for i in instructions {
    if !m.contains_key(&i.0) {
      m.insert(i.0, vec![i.1]);
    } else {
      if let Some(val) = m.get_mut(&i.0) { val.push(i.1); };
    }
  }
  m
}

#[derive(PartialOrd, Ord, PartialEq, Eq, Debug)]
enum Location {
  At(i32, i32),
  From(i32, i32, String),
  Between(String, String),
  Equidistant(String, String)
}

fn parse_instruction(s: &str) -> Vec<(String, Location)> {
  let words: Vec<String> = s
    .split_ascii_whitespace()
    .map(|x| x.to_string())
    .collect();

  if words.contains(&String::from("at")) {
    let nums: Vec<&str> = words[3].split(",").collect();
    vec![(words[0].to_string(), Location::At(nums[0].parse().unwrap(), nums[1].parse().unwrap()))]
  } else if words.contains(&String::from("from")) {
    let nums: Vec<i32> = words[2].split(",").map(|n| n.parse().unwrap()).collect();
    let i1 = (words[0].to_string(), Location::From(nums[0], nums[1], words[4].clone()));
    let i2 = (words[4].clone(), Location::From(-nums[0], -nums[1], words[0].to_string()));
    vec![i1, i2]
  } else {
    let i1 = (words[0].to_string(), Location::Between(words[3].clone(), words[5].clone()));
    let i2 = (words[3].to_string(), Location::Equidistant(words[5].clone(), words[0].clone()));
    let i3 = (words[5].to_string(), Location::Equidistant(words[3].clone(), words[0].clone()));
    vec![i1, i2, i3]
  }
}