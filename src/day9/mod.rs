pub fn solve_p1(file: &str) -> usize {
  let mut grid: Vec<Vec<char>> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| x.chars().collect())
    .collect();

  let mut done = false;
  while !done {
    done = !fill_traces(&mut grid);
  }

  let mut total: usize = 0;
  for i in 0..grid.len() {
    for j in 0..grid[i].len() {
      total += base_value(grid[i][j]) * (1 + i + (j*1000));
    }
  }

  total
}

fn fill_traces(grid: &mut Vec<Vec<char>>) -> bool {
  let mut changed = false;
  for row in 0..grid.len() {
    for col in 0..grid[row].len() {
      if grid[row][col] == '.' {
        let new_trace = find_ideal_trace(&grid, row, col);
        grid[row][col] = new_trace;
        if new_trace != '.' {
          changed = true;
        }
      }
    }
  }
  changed
}

fn find_ideal_trace(grid: &Vec<Vec<char>>, row: usize, col: usize) -> char {
  let upper_obs = vec!['#', '-', 'L', 'J'];
  let lower_obs = vec!['#', '-', 'F', '7'];
  let left_obs = vec!['#', '|', 'J', '7'];
  let right_obs = vec!['#', '|', 'F', 'L'];

  let o_top = row == 0 || upper_obs.contains(&grid[row-1][col]);
  let o_bottom = row == grid.len() - 1 || lower_obs.contains(&grid[row+1][col]);
  let o_left = col == 0 || left_obs.contains(&grid[row][col-1]);
  let o_right = col == grid[row].len() - 1 || right_obs.contains(&grid[row][col+1]);

  let obstructions = vec![o_top, o_bottom, o_left, o_right];
  if obstructions.iter().filter(|o| **o).count() == 2 {
    if o_top && o_bottom { '-' }
    else if o_left && o_right { '|' }
    else if o_top && o_left { 'F' }
    else if o_top && o_right { '7' }
    else if o_bottom && o_left { 'L' }
    else { 'J' }
  } else {
    // find connections on each side
    let uppers = vec!['|', 'F', '7'];
    let lefties = vec!['-', 'F', 'L'];
    let bottoms = vec!['|', 'L', 'J'];
    let righties = vec!['-', '7', 'J'];

    let top = row > 0 && uppers.contains(&grid[row-1][col]);
    let left = col > 0 && lefties.contains(&grid[row][col-1]);
    let bottom = row < grid.len() - 1 && bottoms.contains(&grid[row+1][col]);
    let right = col < grid[row].len() - 1 && righties.contains(&grid[row][col+1]);

    let damage = vec![top, left, bottom, right];

    if damage.iter().filter(|d| **d).count() == 2 {
      if top && bottom { '|' }
      else if left && right { '-' }
      else if bottom && right { 'F' }
      else if bottom && left { '7' }
      else if top && right { 'L' }
      else if top && left { 'J' }
      // this means something is fudged up.
      else { 'X' }
    } else {
      '.'
    }
  }

  
}

fn base_value(c: char) -> usize {
  match c {
    '|' => 2,
    '-' => 3,
    'F' => 5,
    '7' => 7,
    'L' => 11,
    'J' => 13,
    _ => 0
  }
}

pub fn solve_p2(_: &str) -> i32 {
  17
}