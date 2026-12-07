use aoc2026::day7;

#[test]
fn test_input_p1() {
  let expected = (10185,13797);
  let actual = day7::solve_p1("tests/input/day6/input");

  assert_eq!(actual, expected);
}