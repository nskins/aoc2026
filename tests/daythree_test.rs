use aoc2026::daythree;

#[test]
fn test_outer_square() {
  let expected = 1;
  let actual = daythree::solve();

  assert_eq!(actual, expected);
}