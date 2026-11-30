use anyhow::Result;
use fancy_regex::Regex;
use utils::{file_reader, harness::{solution, Solve}};

pub struct D11;

#[solution(2016, 11)]
impl Solve for D11 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let inputs = file_reader::read_lines(path);

        let greg = Regex::new(r"(\w+) generator").unwrap();
        let _creg = Regex::new(r"(\w+)-compatible microchip").unwrap();

        for input in inputs {
            for cap in greg.captures_iter(&input) {
                let captures = cap.unwrap();
                for capture in captures.iter() {
                    let _mat = capture.unwrap();
                }
            }
        }

        return Ok("".to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }
}
