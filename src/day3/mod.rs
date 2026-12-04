pub fn solve(file: &str, part2: bool) -> i64 {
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
      while square_length < width && square_length < height {
        let top_left = (i, j);
        let top_right =  (i, j+square_length);
        let bottom_left = (i+square_length, j);
        let bottom_right = (i+square_length, j+square_length);

        // This branch is basically an extension of the below
        // loop with v = 0.
        if is_tree(&lines, top_left.0, top_left.1) &&
           is_tree(&lines, top_right.0, top_right.1) &&
           is_tree(&lines, bottom_left.0, bottom_left.1) &&
           is_tree(&lines, bottom_right.0, bottom_right.1) { 
             total_squares += 1;
           }

        if part2 {
          for h in (1..=(square_length-1)).rev() {
            let v = square_length - h;
            // This condition is to prevent a compiler error
            // called "attempt to subtract with overflow"
            // which occurs on the initialization of `left`.
            if v <= i {
              let top = (i, j);
              let right = (i+h, j+v);
              let bottom = ((i+h)-v, j+v+h);
              let left = (i-v, j+h);
  
              if is_tree(&lines, top.0, top.1) &&
                 is_tree(&lines, right.0, right.1) &&
                 is_tree(&lines, bottom.0, bottom.1) &&
                 is_tree(&lines, left.0, left.1) { 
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