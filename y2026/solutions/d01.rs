use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D01;

#[solution(2026, 1)]
impl Solve for D01 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut inventory: HashMap<i32, i32> = HashMap::new();
        for id in input {
            inventory
                .entry(id.parse().unwrap())
                .and_modify(|f| *f += 1)
                .or_insert(1);
        }
        let mut entries: Vec<(&i32, &i32)> = inventory.iter().collect();
        entries.sort_by_key(|(_, v)| **v);
        entries.reverse();

        return Ok((entries[0].0 * entries[1].0 * entries[2].0).to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut inventory: HashMap<i32, i32> = HashMap::new();
        for id in input {
            inventory
                .entry(id.parse().unwrap())
                .and_modify(|f| *f += 1)
                .or_insert(1);
        }
        let mut entries: Vec<(&i32, &i32)> = inventory.iter().collect();
        entries.sort_by_key(|(_, v)| **v);

        return Ok((entries[0].0 * entries[1].0 * entries[2].0).to_string());
    }
}
