use aoc2026::day6;

#[test]
fn test_input_p1() {
  let expected = 6;
  let actual = day6::solve_p1("tests/input/day6/input");

  assert_eq!(actual, expected);
}

#[test]
fn test_input_p2() {
  let expected = (12,22);
  let actual = day6::solve_p2("tests/input/day6/input");

  assert_eq!(actual, expected);
}