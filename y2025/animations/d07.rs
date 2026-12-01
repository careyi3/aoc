use std::collections::{HashMap, HashSet};

use anyhow::{bail, Result};
use utils::{
    animations::{self, Grid, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d07::D07;

pub struct A07;

#[animation(2025, 7)]
impl Solve for A07 {
    fn part1(input: String, path: &str) -> Result<String> {
        let lines = file_reader::read_lines(path);
        let mut map: HashMap<(i32, i32), char> = HashMap::new();
        let mut start = (0, 0);
        for (y, line) in lines.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == 'S' {
                    start = (x as i32, y as i32);
                }
                map.insert((x as i32, y as i32), c);
            }
        }

        let mut rec = Recorder::new("2025 Day 7");
        rec.frame_delay(200.0);
        let grid = rec.grid("manifold", lines[0].len(), lines.len());
        rec.state(grid, "splitter", "#00ff00")
            .state(grid, "beam", "#ffff00");
        rec.set_all(
            grid,
            map.iter().filter(|(_, c)| **c == '^').map(|(p, _)| *p),
            "splitter",
        );

        let mut splits: HashSet<(i32, i32)> = HashSet::new();
        let mut visited: Vec<(i32, i32)> = vec![];
        walk(&map, start.0, start.1, &mut splits, &mut visited, &mut rec, grid);

        animations::save(rec, "2025_day_7");
        D07::part1(input, path)
    }

    fn part2(_input: String, _path: &str) -> Result<String> {
        bail!("2025 day 7 part 2 has no animation")
    }
}

fn walk(
    map: &HashMap<(i32, i32), char>,
    x: i32,
    y: i32,
    splits: &mut HashSet<(i32, i32)>,
    visited: &mut Vec<(i32, i32)>,
    rec: &mut Recorder,
    grid: Grid,
) {
    if !map.contains_key(&(x, y)) || splits.contains(&(x, y)) || visited.contains(&(x, y)) {
        return;
    }
    visited.push((x, y));
    rec.set(grid, (x, y), "beam");
    rec.marker(grid, "head", (x, y));
    rec.var("splits", splits.len());
    rec.frame(format!("Iteration: {}", visited.len()));
    if map[&(x, y)] != '^' {
        walk(map, x, y + 1, splits, visited, rec, grid);
    } else {
        splits.insert((x, y));
        walk(map, x - 1, y + 1, splits, visited, rec, grid);
        walk(map, x + 1, y + 1, splits, visited, rec, grid);
    }
}
