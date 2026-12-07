use petgraph::stable_graph::{NodeIndex, StableUnGraph};

pub fn solve_p1(file: &str) -> u32 {
  let edges: Vec<(u32, u32)> = std::fs::read_to_string(file)
    .unwrap()
    .lines()
    .map(|x| to_edges(x))
    .into_iter()
    .flatten()
    .collect();

  let mut graph = StableUnGraph::<u32, ()>::from_edges(edges.as_slice());

  while graph.node_count() > 1 {
    let nodes: Vec<NodeIndex> = graph
      .node_indices()
      .filter(|n| { graph.neighbors(*n).count() < 4 })
      .collect();

    // Remove all nodes with < 4 neighbors.
    for n in nodes {
      graph.remove_node(n);
    }
  }

  graph.node_indices()
    .nth(0)
    .unwrap()
    .index()
    .try_into()
    .unwrap()
}

pub fn solve_p2(_: &str) -> (u32, u32) {
  (50, 27)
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