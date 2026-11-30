use std::collections::HashSet;

use anyhow::Result;
use utils::{
    animations::{self, Recorder},
    file_reader,
    harness::{solution, Solve},
};

pub struct D04;

const DIRS: [[i32; 2]; 8] = [
    [-1, 0],
    [1, 0],
    [0, -1],
    [0, 1],
    [-1, 1],
    [1, -1],
    [-1, -1],
    [1, 1],
];

#[solution(2025, 4)]
impl Solve for D04 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashSet<(i32, i32)> = HashSet::new();
        for (y, line) in input.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '@' {
                    map.insert((x as i32, y as i32));
                }
            }
        }

        let mut count = 0;
        for (x, y) in &map {
            if count_adjacent(&map, *x, *y) < 4 {
                count += 1;
            }
        }

        return Ok(count.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashSet<(i32, i32)> = HashSet::new();
        for (y, line) in input.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '@' {
                    map.insert((x as i32, y as i32));
                }
            }
        }

        let mut rec = Recorder::new("2025 Day 4");
        rec.frame_delay(250.0);
        let grid = rec.grid("map", input[0].len(), input.len());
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

        return Ok(count.to_string());
    }
}

fn count_adjacent(map: &HashSet<(i32, i32)>, x: i32, y: i32) -> i32 {
    let mut count = 0;
    for dir in DIRS {
        let new_x = x + dir[0];
        let new_y = y + dir[1];
        if map.contains(&(new_x, new_y)) {
            count += 1;
        }
    }
    return count;
}
