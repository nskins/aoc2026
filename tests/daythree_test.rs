use aoc2026::daythree;

#[test]
fn test_outer_square() {
  let expected = 1;
  let actual = daythree::solve("tests/input/day3/outer_square");

  assert_eq!(actual, expected);
}