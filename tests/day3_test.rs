use aoc2026::day3;

fn helper_p1(expected: i64, file: &str) {
  let actual = day3::solve(file, false);

  assert_eq!(actual, expected);
}

fn helper_p2(expected: i64, file: &str) {
  let actual = day3::solve(file, true);

  assert_eq!(actual, expected);
}

#[test]
fn test_outer_square_p1() {
  helper_p1(1, "tests/input/day3/part1/outer_square");
}

#[test]
fn test_upper_right_square_p1() {
  helper_p1(1, "tests/input/day3/part1/upper_right_square");
}

#[test]
fn test_small_square_p1() {
  helper_p1(1, "tests/input/day3/part1/small_square");
}

#[test]
fn test_chaos_square_p1() {
  helper_p1(1, "tests/input/day3/part1/chaos_square");
}

#[test]
fn test_quilt_square_p1() {
  helper_p1(2, "tests/input/day3/part1/quilt_square");
}

#[test]
fn test_house_square_p1() {
  helper_p1(2, "tests/input/day3/part1/house_square");
}

#[test]
fn test_waves_square_p1() {
  helper_p1(2, "tests/input/day3/part1/waves_square");
}

#[test]
fn test_symm_square_p1() {
  helper_p1(2, "tests/input/day3/part1/symm_square");
}

#[test]
fn test_five_square_p1() {
  helper_p1(5, "tests/input/day3/part1/five_square");
}

#[test]
fn test_jumbo_square_p1() {
  helper_p1(30, "tests/input/day3/part1/jumbo_square");
}

#[test]
fn test_outer_square_p2() {
  helper_p2(1, "tests/input/day3/part2/outer_square");
}

#[test]
fn test_lopped_square_p2() {
  helper_p2(1, "tests/input/day3/part2/lopped_square");
}

#[test]
fn test_diamond_square_p2() {
  helper_p2(1, "tests/input/day3/part2/diamond_square");
}

#[test]
fn test_big_rhom_square_p2() {
  helper_p2(1, "tests/input/day3/part2/big_rhom_square");
}

#[test]
fn test_patch_square_p2() {
  helper_p2(6, "tests/input/day3/part2/patch_square");
}

#[test]
fn test_flaff_square_p2() {
  helper_p2(6, "tests/input/day3/part2/flaff_square");
}

#[test]
fn test_chaos_square_p2() {
  helper_p2(5, "tests/input/day3/part2/chaos_square");
}

#[test]
fn test_jumbo_square_p2() {
  helper_p2(196, "tests/input/day3/part2/jumbo_square");
}