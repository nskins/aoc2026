mod day7;

use std::time::Duration;
use std::time::Instant;

fn main() {

    let part1 = time_to_run_p1();

    println!("Part 1: {:?} ({:.2?})", part1.0, part1.1);

    let part2 = time_to_run_p2();

    println!("Part 2: {:?} ({:.2?})", part2.0, part2.1);
}

// There's probably a much more clever way to write this.
fn time_to_run_p1() -> ((u32, u32), Duration) {
    let now = Instant::now();

    let result = day7::solve_p1("src/day7/input");

    let elapsed = now.elapsed();

    (result, elapsed)
}

fn time_to_run_p2() -> ((u32, u32), Duration) {
    let now = Instant::now();

    let result = day7::solve_p2("src/day7/input");

    let elapsed = now.elapsed();

    (result, elapsed)
}

