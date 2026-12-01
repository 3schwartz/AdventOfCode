use std::{collections::HashMap, fs};

use anyhow::Result;

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day1_data.txt")?;

    let mut counts: HashMap<u32, u32> = HashMap::new();

    let numbers = input
        .lines()
        .map(|s| s.parse::<u32>())
        .collect::<Result<Vec<u32>, _>>()?;

    for number in numbers {
        counts.entry(number).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut sum: u32 = sorted.iter().map(|p| p.0).take(3).product();

    println!("Part 1: {}", sum);

    sorted.sort_by(|a, b| a.1.cmp(b.1));
    sum = sorted.iter().map(|p| p.0).take(3).product();

    println!("Part 2: {}", sum);

    Ok(())
}
