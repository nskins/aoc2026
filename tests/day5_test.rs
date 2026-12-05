use aoc2026::day5;

#[test]
fn test_input_p1() {
  let expected = 4268;
  let actual = day5::solve_p1("tests/input/day5/input");

  assert_eq!(actual, expected);
}

#[test]
fn test_input_p2() {
  let expected = 35332647;
  let actual = day5::solve_p2("tests/input/day5/input");

  assert_eq!(actual, expected);
}