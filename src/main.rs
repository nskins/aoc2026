mod daythree;

use std::time::Instant;

fn main() {
    let now = Instant::now();

    let result = daythree::solve("src/daythree/input");

    let elapsed = now.elapsed();

    println!("{}", result);

    println!("Time: {:.2?}", elapsed);
}

