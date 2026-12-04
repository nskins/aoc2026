use aoc2026::daythree;

#[test]
fn test_outer_square() {
  let expected = 1;
  let actual = daythree::solve("tests/input/day3/outer_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_upper_right_square() {
  let expected = 1;
  let actual = daythree::solve("tests/input/day3/upper_right_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_small_square() {
  let expected = 1;
  let actual = daythree::solve("tests/input/day3/small_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_chaos_square() {
  let expected = 1;
  let actual = daythree::solve("tests/input/day3/chaos_square");

  assert_eq!(actual, expected);
}