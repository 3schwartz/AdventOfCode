use std::fs;

use anyhow::Result;

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day1_data.txt")?;

    println!("Hello, world!");

    Ok(())
}
