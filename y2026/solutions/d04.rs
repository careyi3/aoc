use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D04;

#[solution(2026, 4)]
impl Solve for D04 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut sum = 0;
        for line in input {
            let barcode: Vec<char> = line.chars().collect();
            let mut pattern: Vec<char> = vec![];

            let mut valid = false;
            let mut length = 1;
            while !valid {
                pattern = barcode[0..length].to_vec();
                'outer: for (idx, c) in barcode.iter().enumerate() {
                    let pattern_length = pattern.len();
                    let pattern_c = pattern[idx % pattern_length];
                    if pattern_c != *c && *c != '?' {
                        if pattern[idx % pattern_length] == '?' {
                            pattern[idx % pattern_length] = *c;
                        } else {
                            valid = false;
                            length += 1;
                            break 'outer;
                        }
                    }
                    valid = true;
                }
            }

            sum += length;
        }

        return Ok(sum.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut sum = 0;
        let barcode: Vec<char> = input.join("").chars().collect();
        let mut pattern: Vec<char> = vec![];

        let mut valid = false;
        let mut length = 1;
        while !valid {
            pattern = barcode[0..length].to_vec();
            'outer: for (idx, c) in barcode.iter().enumerate() {
                let pattern_length = pattern.len();
                let pattern_c = pattern[idx % pattern_length];
                if pattern_c != *c && *c != '?' {
                    if pattern[idx % pattern_length] == '?' {
                        pattern[idx % pattern_length] = *c;
                    } else {
                        valid = false;
                        length += 1;
                        break 'outer;
                    }
                }
                valid = true;
            }
        }

        sum += length;

        return Ok(sum.to_string());
    }
}
