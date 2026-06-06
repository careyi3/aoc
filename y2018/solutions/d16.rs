use std::collections::HashMap;

use anyhow::Result;
use utils::{file_reader, harness::SolveResult};

use crate::helpers::computer::Computer;

pub struct D16;

impl SolveResult for D16 {
    fn part1(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut samples: HashMap<i32, i32> = HashMap::new();
        let mut before: [i32; 4] = [0, 0, 0, 0];
        let mut inputs: [i32; 4] = [0, 0, 0, 0];
        let mut after: [i32; 4] = [0, 0, 0, 0];
        for (idx, line) in input.iter().enumerate() {
            let id = (idx / 4) as i32;
            if idx % 4 == 0 {
                before = parse_bracketed(line);
            }
            if idx % 4 == 1 {
                inputs = parse_whitespace(line);
            }
            if idx % 4 == 2 {
                after = parse_bracketed(line);
            }
            if idx % 4 == 3 {
                let mut count = 0;
                for op_name in Computer::op_names() {
                    let mut c = Computer::with_registers(&before);
                    c.execute(op_name, inputs[1], inputs[2], inputs[3]);
                    if c.registers() == after.as_slice() {
                        count += 1;
                    }
                }
                samples.insert(id, count);
            }
        }

        let mut ans = 0;
        for sample in samples.values() {
            if *sample >= 3 {
                ans += 1;
            }
        }

        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut op_map: HashMap<i32, String> = HashMap::new();
        let mut before: [i32; 4] = [0, 0, 0, 0];
        let mut inputs: [i32; 4] = [0, 0, 0, 0];
        let mut after: [i32; 4] = [0, 0, 0, 0];
        for (idx, line) in input.iter().enumerate() {
            let _id = (idx / 4) as i32;
            if idx % 4 == 0 {
                before = parse_bracketed(line);
            }
            if idx % 4 == 1 {
                inputs = parse_whitespace(line);
            }
            if idx % 4 == 2 {
                after = parse_bracketed(line);
            }
            if idx % 4 == 3 {
                let mut matches: Vec<(String, i32)> = vec![];
                for op_name in Computer::op_names() {
                    let mut c = Computer::with_registers(&before);
                    c.execute(op_name, inputs[1], inputs[2], inputs[3]);
                    if c.registers() == after.as_slice() {
                        if !op_map.contains_key(&inputs[0]) {
                            matches.push((op_name.to_string(), inputs[0]));
                        }
                    }
                }
                if matches.len() == 1 {
                    let (val, key) = &matches[0];
                    op_map.insert(*key, val.to_string());
                }
            }
        }

        let ans = 0;

        return Ok(ans.to_string());
    }
}

fn parse_bracketed(line: &str) -> [i32; 4] {
    line.split('[')
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap()
        .split(',')
        .map(|n| n.trim().parse::<i32>().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn parse_whitespace(line: &str) -> [i32; 4] {
    line.split_whitespace()
        .filter_map(|n| n.parse().ok())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}
