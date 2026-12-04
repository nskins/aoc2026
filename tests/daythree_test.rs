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

#[test]
fn test_quilt_square() {
  let expected = 2;
  let actual = daythree::solve("tests/input/day3/quilt_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_house_square() {
  let expected = 2;
  let actual = daythree::solve("tests/input/day3/house_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_waves_square() {
  let expected = 2;
  let actual = daythree::solve("tests/input/day3/waves_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_symm_square() {
  let expected = 2;
  let actual = daythree::solve("tests/input/day3/symm_square");

  assert_eq!(actual, expected);
}

#[test]
fn test_five_square() {
  let expected = 5;
  let actual = daythree::solve("tests/input/day3/five_square");

  assert_eq!(actual, expected);
}


#[test]
fn test_jumbo_square() {
  let expected = 30;
  let actual = daythree::solve("tests/input/day3/jumbo_square");

  assert_eq!(actual, expected);
}