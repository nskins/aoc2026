pub fn solve(file: &str) -> i64 {
  let contents = std::fs::read_to_string(file).unwrap();
  println!("{}", contents);
  11
}