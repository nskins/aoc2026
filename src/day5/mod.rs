pub fn solve(file: &str, part2: bool) -> i64 {
  let ops: Vec<Op> = std::fs::read_to_string(file)
    .unwrap()
    .split_ascii_whitespace()
    .map(|op| parse_operation(op))
    .collect();

  27
}

#[derive(Debug)]
enum Op {
  Append(i8),
  Multiply(i8),
  Divide(i8),
  Replace(i8, i8),
  Octal,
  Strip
}

fn parse_operation(operation: &str) -> Op {
  if operation == "[bksp]" {
    Op::Strip
  }
  else if operation == "[oct]" {
    Op::Octal
  }
  else if operation.contains("->") {
    let a: i8 = operation[1..2].parse().unwrap();
    let b: i8 = operation[4..5].parse().unwrap();
    Op::Replace(a, b)
  }
  else if operation.contains("/") {
    let a: i8 = operation[2..3].parse().unwrap();
    Op::Divide(a)
  }
  else if operation.contains("*") {
    let a: i8 = operation[2..3].parse().unwrap();
    Op::Multiply(a)
  }
  else {
    let a: i8 = operation[1..2].parse().unwrap();
    Op::Append(a)
  }
}

