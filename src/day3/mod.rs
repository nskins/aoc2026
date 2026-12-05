pub fn solve(file: &str, part2: bool) -> i64 {
  let lines: Vec<Vec<char>> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| x.chars().collect())
    .collect();

  let height = lines.len();
  let width = lines[0].len();

  let mut total_squares = 0;

  // It doesn't speed up much but we don't need to check the last row/col
  // with (i,j) at the top/top-left because a square won't be possible.
  for i in 0..=(height-2) {
    for j in 0..=(width-2) {
      // If (i,j) isn't a tree, we know this (i,j) can't form any squares.
      if !is_tree(&lines, i, j) { continue; }

      let mut square_length = 1;
      while square_length < width && square_length < height {
        let lower_h = if part2 { 1 } else { square_length };
        let upper_h = if part2 { width - 1 - j } else { square_length };
          for h in lower_h..=upper_h {
            if square_length >= h {
              let v = if square_length > h { square_length - h } else { 0 };
              // This condition is to prevent a compiler error
              // called "attempt to subtract with overflow"
              // which occurs due to `i-v`.
              if v <= i {
                if is_tree(&lines, i, j) &&
                  is_tree(&lines, i+h, j+v) &&
                  is_tree(&lines, (i+h)-v, j+v+h) &&
                  is_tree(&lines, i-v, j+h) {
                    total_squares += 1;
                  }
              }
            }
        }
        square_length += 1;
      }
    }
  }
  total_squares
}

fn is_tree(lines: &Vec<Vec<char>>, t: usize, u: usize) -> bool {
  t < lines.len() &&
  u < lines[t].len() &&
  lines[t][u] == '#'
}