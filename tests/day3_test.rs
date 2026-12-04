use aoc2026::day3;

fn helper(expected: i64, file: &str) {
  let actual = day3::solve(file);

  assert_eq!(actual, expected);
}

#[test]
fn test_outer_square() {
  helper(1, "tests/input/day3/outer_square");
}

#[test]
fn test_upper_right_square() {
  helper(1, "tests/input/day3/upper_right_square");
}

#[test]
fn test_small_square() {
  helper(1, "tests/input/day3/small_square");
}

#[test]
fn test_chaos_square() {
  helper(1, "tests/input/day3/chaos_square");
}

#[test]
fn test_quilt_square() {
  helper(2, "tests/input/day3/quilt_square");
}

#[test]
fn test_house_square() {
  helper(2, "tests/input/day3/house_square");
}

#[test]
fn test_waves_square() {
  helper(2, "tests/input/day3/waves_square");
}

#[test]
fn test_symm_square() {
  helper(2, "tests/input/day3/symm_square");
}

#[test]
fn test_five_square() {
  helper(5, "tests/input/day3/five_square");
}

#[test]
fn test_jumbo_square() {
  helper(30, "tests/input/day3/jumbo_square");
}