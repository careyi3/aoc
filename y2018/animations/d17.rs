use std::collections::{HashMap, HashSet};

use anyhow::{bail, Result};
use utils::{
    animations::{self, Grid, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d17::{inside_basin, parse_line, D17};

const MARGIN: i32 = 2;

pub struct A17;

#[animation(2018, 17)]
impl Solve for A17 {
    fn part1(input: String, path: &str) -> Result<String> {
        let lines = file_reader::read_lines(path);
        let mut map: HashMap<(i32, i32), char> = HashMap::new();
        for line in &lines {
            for point in parse_line(line)? {
                map.insert(point, '#');
            }
        }
        let x_min = map.keys().map(|(x, _)| *x).min().unwrap_or(0);
        let x_max = map.keys().map(|(x, _)| *x).max().unwrap_or(0);
        let y_max = map.keys().map(|(_, y)| *y).max().unwrap_or(0);

        let mut flow = Flow::new(&map, x_min, x_max, y_max);
        let mut visited: HashSet<(i32, i32)> = HashSet::new();
        walk(&mut map, &mut visited, &mut flow, y_max, 500, 0);

        animations::save(flow.rec, "2018_day_17");
        D17::part1(input, path)
    }

    fn part2(_input: String, _path: &str) -> Result<String> {
        bail!("2018 day 17 part 2 has no animation")
    }
}

struct Flow {
    rec: Recorder,
    grid: Grid,
    x_offset: i32,
}

impl Flow {
    fn new(map: &HashMap<(i32, i32), char>, x_min: i32, x_max: i32, y_max: i32) -> Self {
        let x_offset = x_min - MARGIN;
        let mut rec = Recorder::new("2018 Day 17");
        rec.frame_delay(250.0);
        let grid = rec.grid(
            "ground",
            (x_max - x_min + 1 + 2 * MARGIN) as usize,
            (y_max + 1) as usize,
        );
        rec.state(grid, "clay", "#8b5a2b")
            .state(grid, "flowing", "#7ec8e3")
            .state(grid, "settled", "#1f4fd1");
        rec.set_all(grid, map.keys().map(|(x, y)| (x - x_offset, *y)), "clay");
        Self {
            rec,
            grid,
            x_offset,
        }
    }

    fn visit(&mut self, x: i32, y: i32) {
        let at = (x - self.x_offset, y);
        self.rec.set(self.grid, at, "flowing");
        self.rec.marker(self.grid, "water", at);
        self.rec.camera(self.grid, at, 8.0);
        let step = self.rec.frames();
        self.rec.frame(format!("Iteration: {}", step));
    }

    fn settle(&mut self, x: i32, y: i32) {
        self.rec.set(self.grid, (x - self.x_offset, y), "settled");
    }
}

fn walk(
    map: &mut HashMap<(i32, i32), char>,
    visited: &mut HashSet<(i32, i32)>,
    flow: &mut Flow,
    y_max: i32,
    x: i32,
    y: i32,
) {
    if y > y_max {
        return;
    }
    if map.contains_key(&(x, y)) || visited.contains(&(x, y)) {
        return;
    }
    visited.insert((x, y));
    flow.visit(x, y);
    for (idx, (xp, yp)) in [(0, 1), (-1, 0), (1, 0)].iter().enumerate() {
        if idx > 0 {
            if map.contains_key(&(x + xp, y + 1)) || map.contains_key(&(x, y + 1)) {
                walk(map, visited, flow, y_max, x + xp, y + yp);
            }
        } else {
            walk(map, visited, flow, y_max, x + xp, y + yp);
        }
        if inside_basin(map, x, y) {
            map.insert((x, y), '~');
            flow.settle(x, y);
        }
    }
}
