use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use anyhow::Result;

fn get_distance(start: u128, roads: &HashMap<u128, Vec<u128>>) -> HashSet<(u128, u128)> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut visited: HashMap<u128, u128> = HashMap::from([(start, 0)]);

    while let Some((from, mut distance)) = queue.pop_front() {
        let tos = roads.get(&from).unwrap();

        distance += 1;

        for to in tos {
            if visited.contains_key(to) {
                continue;
            }

            visited.insert(*to, distance);
            queue.push_back((*to, distance));
        }
    }

    visited.into_iter().collect()
}

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day6_data.txt")?;

    let mut roads = HashMap::<u128, Vec<u128>>::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split('-').collect();
        assert_eq!(parts.len(), 2);

        let from: u128 = parts[0].parse()?;
        let tos: Vec<u128> = parts[1]
            .split(',')
            .map(|v| v.parse())
            .collect::<Result<Vec<u128>, _>>()?;

        roads.entry(from).or_default().extend(tos.iter());

        for to in tos {
            roads.entry(to).or_default().push(from);
        }
    }

    let mut corners: Vec<u128> = Vec::new();
    for (from, tos) in &roads {
        if tos.len() == 2 {
            corners.push(*from);
        }
    }
    assert_eq!(corners.len(), 4);

    let mut distances: Vec<HashSet<(u128, u128)>> = vec![];
    for corner in corners {
        distances.push(get_distance(corner, &roads));
    }

    let common = distances
        .into_iter()
        .reduce(|acc, s| acc.intersection(&s).copied().collect())
        .unwrap_or_default();
    assert_eq!(common.len(), 1);

    println!(
        "Part 1: {}",
        common.iter().next().copied().unwrap_or_default().0
    );

    Ok(())
}
