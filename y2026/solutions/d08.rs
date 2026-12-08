use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D08;

#[solution(2026, 8)]
impl Solve for D08 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let mut tokens: Vec<String> = vec![];

        for line in input {
            let (_, token) = line.split_once(": ").unwrap();
            tokens.push(token.to_string());
        }

        let mut seed: Vec<char> = tokens[0].chars().collect();
        let password_start: usize = tokens[1].parse().unwrap();
        let password_length: usize = tokens[2].parse().unwrap();

        let mut i = 0;
        while seed.len() < password_start + password_length {
            let mut slice = seed[i..(i + i + 1)].to_vec();
            slice.reverse();
            seed.append(&mut slice);
            i += 1;
        }

        return Ok(
            seed[password_start - 1..(password_start - 1 + password_length)]
                .iter()
                .collect(),
        );
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let mut tokens: Vec<String> = vec![];

        for line in input {
            let (_, token) = line.split_once(": ").unwrap();
            tokens.push(token.to_string());
        }

        let seed: Vec<char> = tokens[0].chars().collect();
        let password_start: usize = tokens[1].parse().unwrap();
        let password_length: usize = tokens[2].parse().unwrap();

        let mut ans = "".to_string();

        for p in 0..password_length {
            let mut n = 0;
            let mut len = seed.len();
            while len <= 100000000000000 + password_start - 1 + p {
                n += 1;
                len += n;
            }
            let mut target = 100000000000000 + password_start - 1 + p;
            let mut i = n;
            while target >= seed.len() {
                let new_idx = target - (len - i);
                target = 2 * i - 2 - new_idx;

                len = seed.len();
                n = 0;
                while len <= target {
                    n += 1;
                    len += n;
                }
                i = n;
            }
            ans.push_str(&seed[target].to_string());
        }

        return Ok(ans);
    }
}
