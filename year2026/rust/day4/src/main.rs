use std::fs;

use anyhow::Result;

fn main() -> Result<()> {
    let input = fs::read_to_string("./data/day4_data.txt")?;

    let mut sum = 0;
    for line in input.lines() {
        sum += get_instructions(line);
    }

    println!("Part 1: {}", sum);

    let one_line: String = input.lines().collect();

    println!("Part 2: {}", get_instructions(&one_line));

    Ok(())
}

fn get_instructions(input: &str) -> usize {
    let chars: Vec<char> = input.chars().collect();

    let length = chars.len();
    // let mut position = length;
    let mut seq_len = 0;

    loop {
        seq_len += 1;
        if seq_len == length {
            break;
        }

        let mut seq_ok = true;

        for i in 0..seq_len {
            let mut idx = i;
            let mut char_current = chars[idx];

            loop {
                idx += seq_len;
                if length <= idx {
                    break;
                }
                let char_next = chars[idx];
                if char_next == '?' {
                    continue;
                }
                if char_current == '?' {
                    char_current = char_next;
                    continue;
                }
                if char_current != char_next {
                    seq_ok = false;
                    break;
                }
            }

            if !seq_ok {
                seq_ok = false;
                break;
            }
        }

        if seq_ok {
            break;
        }
    }

    seq_len
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_foo() {
        // Arrange
        let inputs: Vec<(&str, usize)> = vec![("o??v???y", 5), ("??bg?v??", 4), ("??b?????", 1)];

        for (input, expected) in inputs {
            // Act
            let actual = get_instructions(input);

            // Assert
            assert_eq!(actual, expected);
        }
    }
}
