use std::{collections::HashSet, fs};

use anyhow::Result;

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day5_data.txt")?;

    let buttons: Vec<&str> = input.split_whitespace().collect();
    // assert_eq!(buttons.len(), 3);

    let mut first_set = HashSet::new();
    let mut second_set = HashSet::new();
    let mut third_set = HashSet::from([0]);

    for first in &buttons {
        let mut first_value = 0;
        first_value = push_button(first, first_value)?;
        if !first_set.insert(first_value) {
            continue;
        }

        for second in &buttons {
            let second_value = push_button(second, first_value)?;
            if !second_set.insert(second_value) {
                continue;
            }

            for third in &buttons {
                let third_value = push_button(third, second_value)?;
                third_set.insert(third_value);
            }
        }
    }

    let union: HashSet<u128> = [&first_set, &second_set, &third_set]
        .into_iter()
        .flat_map(|s| s.iter().copied())
        .collect();

    let sum = union.iter().fold(0, |s, v| s + v);

    println!("Part 1: {}", sum);

    Ok(())
}

fn push_button(b: &str, value: u128) -> Result<u128> {
    if b == "[bksp]" {
        return Ok(value / 10);
    } else if b == "[oct]" {
        let updated = format!("{value:o}").parse::<u128>()?;
        return Ok(updated);
    } else if &b[1..2] == "*" {
        let operator: u128 = b[2..b.len() - 1].parse()?;
        return Ok(value * operator);
    } else if &b[1..2] == "/" {
        let operator: u128 = b[2..b.len() - 1].parse()?;
        return Ok(value / operator);
    } else if b.contains("->") {
        let parts: Vec<&str> = b[1..b.len() - 1].split("->").collect();
        assert_eq!(parts.len(), 2);
        let first = parts[0];
        let second = parts[1];

        let value_str = format!("{}", value);
        let value_str_replaced = value_str.replace(first, second);

        let value_updated = value_str_replaced.parse()?;
        return Ok(value_updated);
    } else {
        let operator: u128 = b[1..b.len() - 1].parse()?;
        return Ok(value * 10 + operator);
    }
}
