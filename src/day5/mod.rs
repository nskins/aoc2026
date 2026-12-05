use std::collections::HashSet;

pub fn solve(file: &str, _: bool) -> i32 {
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
        let mut value = 0;
        update(&mut value, &ops[i]);
        update(&mut value, &ops[j]);
        update(&mut value, &ops[k]);
        set.insert(value);
      }
    }
  }
  set.iter().sum()
}

fn update(value: &mut i32, op: &Op) {
  match op {
    Op::Append(a) => {
      *value = format!("{}{}", *value, a)
        .parse()
        .unwrap();
    }
    Op::Multiply(a) => {
      *value *= a
    }
    Op::Divide(a) => {
      *value /= a
    }
    Op::Replace(a, b) => {
      *value = (*value).to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .unwrap();
    }
    Op::Octal => {
      *value = format!("{:o}", *value).parse().unwrap();
    }
    Op::Strip => {
      let s = (*value).to_string();
      if s.len() == 1 {
        *value = 0
      } else {
        let stripped = &s[0..(s.len()-1)];
        *value = stripped.parse().unwrap();
      }
    }
  }
}

#[derive(Debug)]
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
