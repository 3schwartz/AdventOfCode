use std::{collections::HashSet, fs};

use anyhow::Result;

fn is_outside(coord: (i32, i32), x_max: i32, y_max: i32) -> bool {
    coord.0 > x_max || coord.1 > y_max
}

fn rotate(x: i32, y: i32) -> (i32, i32) {
    (-y, x)
}

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day3_data.txt")?;

    let mut coords = HashSet::new();

    let mut y_max = 0;
    let mut x_max = 0;

    for (y, line) in input.lines().enumerate() {
        y_max = y as i32;

        for (x, c) in line.chars().enumerate() {
            x_max = x as i32;

            if c == '#' {
                coords.insert((x as i32, y as i32));
            }
        }
    }

    let mut squares = 0;

    for (x_, y_) in &coords {
        let x = *x_;
        let y = *y_;

        let mut offset = 1;
        while offset + x <= x_max && offset + y <= y_max {
            let right_corner = (x + offset, y);
            let lower_coner = (x, y + offset);
            let diagonal_corner = (x + offset, y + offset);

            offset += 1;

            if is_outside(right_corner, x_max, y_max)
                || is_outside(lower_coner, x_max, y_max)
                || is_outside(diagonal_corner, x_max, y_max)
            {
                continue;
            }

            if coords.contains(&right_corner)
                && coords.contains(&lower_coner)
                && coords.contains(&diagonal_corner)
            {
                squares += 1;
            }
        }
    }

    println!("Part 1: {}", squares);

    squares = 0;

    for (x_, y_) in &coords {
        let x = *x_;
        let y = *y_;

        let mut offset = (1, 0);
        while (offset.0 + x <= x_max) || (offset.0 + y <= y_max) {
            let mut rotation = offset;
            offset = (offset.0 + 1, 0);

            while rotation.0 != 0 {
                let mut x_r = rotation.0;
                let mut y_r = rotation.1;

                let right_corner = (x + x_r, y + y_r);

                (x_r, y_r) = rotate(x_r, y_r);
                let lower_coner = (right_corner.0 + x_r, right_corner.1 + y_r);

                (x_r, y_r) = rotate(x_r, y_r);
                let diagonal_corner = (lower_coner.0 + x_r, lower_coner.1 + y_r);

                rotation = (rotation.0 - 1, rotation.1 + 1);

                if is_outside(right_corner, x_max, y_max)
                    || is_outside(lower_coner, x_max, y_max)
                    || is_outside(diagonal_corner, x_max, y_max)
                {
                    continue;
                }

                if coords.contains(&right_corner)
                    && coords.contains(&lower_coner)
                    && coords.contains(&diagonal_corner)
                {
                    squares += 1;
                }
            }
        }
    }

    println!("Part 2: {}", squares);

    Ok(())
}
