use anyhow::Result;
use utils::{file_reader, harness::{solution, Solve}};

use crate::helpers::computer::Computer;

pub struct D19;

#[solution(2018, 19)]
impl Solve for D19 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let ans = solve(path, &[0, 0, 0, 0, 0, 0]);
        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let ans = solve(path, &[1, 0, 0, 0, 0, 0]);
        return Ok(ans.to_string());
    }
}

fn solve(path: &str, initial: &[i32]) -> i64 {
    let input = file_reader::read_lines(path);

    let mut computer = Computer::with_registers(initial);
    for line in input {
        if line.starts_with("#") {
            let idx: usize = line.split(" ").collect::<Vec<_>>()[1].parse().unwrap();
            computer.set_ip_register(idx);
        } else {
            computer.add_instruction(line);
        }
    }

    computer.step();
    while computer.instruction_pointer() >= 17 {
        if !computer.step() {
            break;
        }
    }

    let n = *computer.registers().iter().max().unwrap() as i64;
    sigma(n)
}

fn sigma(n: i64) -> i64 {
    let mut sum = 0;
    let mut d = 1;
    while d * d <= n {
        if n % d == 0 {
            sum += d;
            if d != n / d {
                sum += n / d;
            }
        }
        d += 1;
    }
    sum
}
