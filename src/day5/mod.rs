use std::collections::HashSet;

pub fn solve_p1(file: &str) -> i32 {
  let ops: Vec<Op> = std::fs::read_to_string(file)
    .unwrap()
    .split_ascii_whitespace()
    .map(|op| parse_operation(op))
    .collect();

  let mut set: HashSet<i32> = HashSet::new();

  let last = ops.len() - 1;
  for i in 0..=last {
    for j in 0..=last {
      for k in 0..=last {
        let value = 0;
        let p1 = update(value, &ops[i]);
        let p2 = update(p1, &ops[j]);
        let p3 = update(p2, &ops[k]);
        set.insert(p3);
      }
    }
  }
  set.iter().sum()
}

pub fn solve_p2(file: &str) -> i32 {
  let ops: Vec<Op> = std::fs::read_to_string(file)
    .unwrap()
    .split_ascii_whitespace()
    .map(|op| parse_operation(op))
    .collect();

  let mut set: HashSet<i32> = HashSet::new();

  go_deep(0, &ops, &mut set);
  set.iter().sum()
}

fn go_deep(n: i32, ops: &Vec<Op>, set: &mut HashSet<i32>) {
  if !set.contains(&n) {
    set.insert(n);
    for i in 0..=(ops.len()-1) {
      let new = update(n, &ops[i]);
      go_deep(new, ops, set);
    }
  }
}

fn update(value: i32, op: &Op) -> i32 {
  let new = match op {
    Op::Append(a) => {
      format!("{}{}", value, a)
        .parse()
        .unwrap()
    }
    Op::Multiply(a) => {
      value * a
    }
    Op::Divide(a) => {
      value / a
    }
    Op::Replace(a, b) => {
      value.to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .unwrap()
    }
    Op::Octal => {
      format!("{:o}", value).parse().unwrap()
    }
    Op::Strip => {
      let s = value.to_string();
      if s.len() == 1 {
        0
      } else {
        let stripped = &s[0..(s.len()-1)];
        stripped.parse().unwrap()
      }
    }
  };

  if new < 10000 { new } else { value }
}

enum Op {
  Append(i32),
  Multiply(i32),
  Divide(i32),
  Replace(i32, i32),
  Octal,
  Strip
}

fn parse_operation(op: &str) -> Op {
  if op == "[bksp]" {
    Op::Strip
  }
  else if op == "[oct]" {
    Op::Octal
  }
  else if op.contains("->") {
    Op::Replace(at(op, 1), at(op, 4))
  }
  else if op.contains("/") {
    Op::Divide(at(op, 2))
  }
  else if op.contains("*") {
    Op::Multiply(at(op, 2))
  }
  else {
    Op::Append(at(op, 1))
  }
}

fn at(s: &str, i: usize) -> i32 { s[i..i+1].parse().unwrap() }
