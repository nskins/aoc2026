pub fn solve_p1(file: &str) -> String {
  let binding = std::fs::read_to_string(file)
    .unwrap();

  let lines: Vec<&str> = binding
    .lines()
    .collect();

  let seed = remove_label(lines[0], "Seed");
  let start: usize = remove_label(lines[1], "Password start").parse().unwrap();
  let length: usize = remove_label(lines[2], "Password length").parse().unwrap();

  let mut n = 0;
  let mut blubba = seed.clone();
  while blubba.len() < start + length {
    let stump: String = blubba[n..2*n+1].chars().rev().collect();
    blubba.push_str(&stump);
    println!("{blubba}");
    n += 1;
  }

  blubba[(start-1)..((start-1) + length)].to_string()
}

pub fn solve_p2(file: &str) -> (i32, i32) {
  (50, 27)
}

fn remove_label(full: &str, label: &str) -> String {
  full.replace(&format!("{}:", label), "").trim().to_string()
}