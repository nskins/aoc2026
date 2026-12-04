mod day3;

use std::time::Instant;

fn main() {
    let now = Instant::now();

    let result = day3::solve("src/day3/input");

    let elapsed = now.elapsed();

    println!("{}", result);

    println!("Time: {:.2?}", elapsed);
}

