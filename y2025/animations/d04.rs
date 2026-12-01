use std::collections::HashSet;

use anyhow::{bail, Result};
use utils::{
    animations::{self, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d04::{count_adjacent, D04};

pub struct A04;

#[animation(2025, 4)]
impl Solve for A04 {
    fn part1(_input: String, _path: &str) -> Result<String> {
        bail!("2025 day 4 part 1 has no animation")
    }

    fn part2(input: String, path: &str) -> Result<String> {
        let lines = file_reader::read_lines(path);

        let mut map: HashSet<(i32, i32)> = HashSet::new();
        for (y, line) in lines.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '@' {
                    map.insert((x as i32, y as i32));
                }
            }
        }

        let mut rec = Recorder::new("2025 Day 4");
        rec.frame_delay(250.0);
        let grid = rec.grid("map", lines[0].len(), lines.len());
        rec.state(grid, "roll", "#0a0a0a")
            .state(grid, "removed", "#ffff00");
        rec.set_all(grid, map.iter().copied(), "roll");
        rec.frame("Start");

        let mut count = 0;
        let mut step = 0;
        loop {
            let mut to_remove: Vec<(i32, i32)> = vec![];
            for (x, y) in &map {
                if count_adjacent(&map, *x, *y) < 4 {
                    count += 1;
                    to_remove.push((*x, *y));
                }
            }
            if to_remove.is_empty() {
                break;
            }
            for coords in &to_remove {
                map.remove(coords);
            }
            rec.set_all(grid, to_remove.iter().copied(), "removed");
            rec.var("removed", count);
            rec.frame(format!("Iteration: {}", step));
            rec.set_all(grid, to_remove.iter().copied(), "empty");
            step += 1;
        }

        animations::save(rec, "2025_day_4");
        D04::part2(input, path)
    }
}
