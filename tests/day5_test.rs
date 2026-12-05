use aoc2026::day5;

fn helper_p1(expected: i64, file: &str) {
  let actual = day5::solve(file, false);

  assert_eq!(actual, expected);
}

#[test]
fn test_input_p1() {
  helper_p1(4268, "tests/input/day5/part1/input");
}