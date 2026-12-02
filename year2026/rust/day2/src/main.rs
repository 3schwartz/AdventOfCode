use std::{collections::HashMap, fs};

use anyhow::{Result, anyhow};

fn find_distance(
    input: &Vec<char>,
    lookup: &HashMap<&char, HashMap<char, usize>>,
) -> Result<usize> {
    let mut position = 'r';

    let mut total_distance = 0;

    for c in input {
        if !c.is_alphabetic() {
            continue;
        }

        let lengths = lookup
            .get(&position)
            .ok_or(anyhow!("Lookup: {}", position))?;

        let distance = lengths
            .get(&c)
            .ok_or(anyhow!("Distance {} for {}", c, position))?;

        total_distance += distance;
        position = *c;
    }

    Ok(total_distance)
}

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day2_data.txt")?;
    // let input = "groovyyoyo";

    let seq: Vec<char> = "roygbv".chars().collect();

    let mut lookup: HashMap<&char, HashMap<char, usize>> = HashMap::new();

    for (i, c) in seq.iter().enumerate() {
        let mut idx = i + 1;

        let mut lengths = HashMap::new();

        loop {
            let c_tmp = seq[idx % seq.len()];

            lengths.insert(c_tmp, idx - i);

            if &c_tmp == c {
                break;
            }

            idx += 1;
        }

        lookup.insert(c, lengths);
    }

    let mut input_chars = input
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<Vec<char>>();

    let part_1 = find_distance(&input_chars, &lookup)?;

    println!("Part 1: {}", part_1);

    // let mut c_count = HashMap::new();
    // for c in input.chars() {
    //     c_count.entry(c).and_modify(|k| *k += 1).or_insert(1);
    // }

    // let mut total_distance_part_2 = (c_count.len() - 1) * 5 + 6;
    // for c in seq {
    //     if !c_count.contains_key(&c) {
    //         continue;
    //     }
    //     total_distance_part_2 += (c_count.get(&c).unwrap() - 1) * 6;
    // }

    // println!("Part 2: {}", total_distance_part_2);

    let lookup_cmp: HashMap<char, u8> =
        HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    input_chars.sort_by(|a, b| lookup_cmp.get(b).unwrap().cmp(lookup_cmp.get(a).unwrap()));
    let part_2 = find_distance(&input_chars, &lookup)?;

    println!("Part 2: {}", part_2);

    Ok(())
}
