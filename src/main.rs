mod day3;

use std::time::Duration;
use std::time::Instant;

fn main() {

    let part1 = time_to_run(false);

    println!("Part 1: {} ({:.2?})", part1.0, part1.1);

    let part2 = time_to_run(true);

    println!("Part 2: {} ({:.2?})", part2.0, part2.1);
}

// There's probably a much more clever way to write this.
fn time_to_run(part2: bool) -> (i64, Duration) {
    let now = Instant::now();

    let result = day3::solve("src/day3/input", part2);

    let elapsed = now.elapsed();

    (result, elapsed)
}

