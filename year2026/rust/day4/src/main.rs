use std::fs;

use anyhow::Result;

fn main() -> Result<()> {
    // let input = fs::read_to_string("./data/day1_data.txt")?;

    println!("Hello, world!");

    Ok(())
}

#[cfg(test)]
mod test {
    // use super::*;

    fn get_instructions(input: &str) -> usize {
        let chars: Vec<char> = input.chars().collect();

        let length = chars.len();
        let mut position = length;

        loop {
            position = position / 2;
            if position == 0 {
                break;
            }

            for i in 0..position {
                let mut initial = chars[position];

                let mut next = i;
                let mut seq_ok = true;

                loop {
                    next += position;
                    if length == next {
                        break;
                    }
                    let next_char = chars[next];
                    if next_char == '?' {
                        continue;
                    }
                    if initial == '?' {
                        initial = next_char;
                        continue;
                    }
                    if initial != next_char {
                        seq_ok = false;
                        break;
                    }
                }

                if seq_ok {
                    return position + 1;
                }
            }
        }

        0
    }

    #[test]
    fn test_foo() {
        // Arrange
        let input = "o??v???y";

        // Act
        let actual = get_instructions(input);

        // Assert
        assert_eq!(actual, 5);
    }
}
