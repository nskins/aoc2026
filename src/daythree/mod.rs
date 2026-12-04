pub fn solve(file: &str) -> i64 {
  let lines: Vec<Vec<char>> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| x.chars().collect())
    .collect();

  let height = lines.len();
  let width = lines[0].len();

  let mut total_squares = 0;

  for i in 0..=(height-1) {
    for j in 0..=(width-1) {
      let mut square_length = 1;
      while j + square_length < width && i + square_length < height {
        let top_left = (i, j);
        let top_right =  (i, j+square_length);
        let bottom_left = (i+square_length, j);
        let bottom_right = (i+square_length, j+square_length);

        if is_tree(lines[top_left.0][top_left.1]) &&
           is_tree(lines[top_right.0][top_right.1]) &&
           is_tree(lines[bottom_left.0][bottom_left.1]) &&
           is_tree(lines[bottom_right.0][bottom_right.1]) { 
             total_squares += 1;
           }
        
        square_length += 1;
      }
    }
  }
  total_squares
}

fn is_tree(c: char) -> bool {
  c == '#'
}