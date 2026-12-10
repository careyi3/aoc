use anyhow::Result;
use utils::{file_reader, harness::{solution, Solve}};

pub struct D11;

#[solution(2026, 11)]
impl Solve for D11 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }
}
