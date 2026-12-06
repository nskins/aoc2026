use petgraph::graph::UnGraph;

pub fn solve_p1(file: &str) -> i32 {
  let edges: Vec<(u32, u32)> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| to_edges(x))
    .into_iter()
    .flatten()
    .collect();


  let graph = UnGraph::<u32, ()>::from_edges(edges.as_slice());
  50
}

pub fn solve_p2(file: &str) -> i32 {
  50
}

fn to_edges(s: &str) -> Vec<(u32, u32)> {
  let parts: Vec<&str> = s.split('-').collect();
  let destinations: Vec<&str> = parts[1].split(',').collect();

  let source: u32 = parts[0].parse().unwrap();
  destinations.iter().map(|d| {
    let dest: u32 = d.parse().unwrap();
    (source, dest)
  }).collect()
}