use aoc2026::day8;

#[test]
fn test_input_p1() {
  let expected = "dceacbed";
  let actual = day8::solve_p1("tests/input/day8/input");

  assert_eq!(actual, expected);
}