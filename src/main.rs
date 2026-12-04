mod day3;

use std::time::Instant;

fn main() {
    let now = Instant::now();

    let part1 = day3::solve("src/day3/input", false);

    let elapsed = now.elapsed();

    println!("Part 1: {} ({:.2?})", part1, elapsed);

    let part2 = day3::solve("src/day3/input", true);

    println!("Part 2: {}", part2);
}

