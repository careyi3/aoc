use anyhow::Result;
use std::collections::{HashMap, HashSet};
use utils::{
    animations::{self, Grid, Recorder},
    file_reader,
    harness::{solution, Solve},
};

pub struct D17;

#[solution(2018, 17)]
impl Solve for D17 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let mut map: HashMap<(i32, i32), char> = HashMap::new();

        let mut y_min = 1500;
        let mut y_max = 0;
        let mut x_min = 1500;
        let mut x_max = 0;
        for line in &input {
            let points = parse_line(line)?;
            for (x, y) in points {
                if y < y_min {
                    y_min = y;
                }
                if y > y_max {
                    y_max = y;
                }
                if x < x_min {
                    x_min = x;
                }
                if x > x_max {
                    x_max = x;
                }
                map.insert((x, y), '#');
            }
        }

        let mut visited: HashSet<(i32, i32)> = HashSet::new();
        let mut anim = Animation::new(&map, x_min, x_max, y_max);

        walk(
            &mut map,
            &mut visited,
            &mut anim,
            (x_max, y_max),
            500,
            0,
        );

        animations::save(anim.rec, "2018_day_17");

        let mut count = 0;
        for y in y_min..=y_max {
            for x in x_min..=x_max {
                if visited.contains(&(x, y)) {
                    count += 1;
                }
            }
        }

        return Ok(count.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }
}

fn parse_line(line: &str) -> Result<Vec<(i32, i32)>> {
    let split = line.split(", ").collect::<Vec<&str>>();
    let point = split[0].split("=").collect::<Vec<&str>>();
    let range = split[1].split("=").collect::<Vec<&str>>();

    let mut points: Vec<(i32, i32)> = vec![];
    if point[0] == "x" {
        let x = point[1].parse::<i32>()?;
        let ys: Vec<i32> = range[1]
            .split("..")
            .map(|y| y.parse::<i32>().unwrap())
            .collect();
        for y in ys[0]..=ys[1] {
            points.push((x, y));
        }
    } else {
        let y = point[1].parse::<i32>()?;
        let xs: Vec<i32> = range[1]
            .split("..")
            .map(|x| x.parse::<i32>().unwrap())
            .collect();
        for x in xs[0]..=xs[1] {
            points.push((x, y));
        }
    }
    Ok(points)
}

const MARGIN: i32 = 2;

struct Animation {
    rec: Recorder,
    grid: Grid,
    x_offset: i32,
}

impl Animation {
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
    anim: &mut Animation,
    max: (i32, i32),
    x: i32,
    y: i32,
) {
    if y > max.1 {
        return;
    }
    if map.contains_key(&(x, y)) || visited.contains(&(x, y)) {
        return;
    }
    visited.insert((x, y));
    anim.visit(x, y);
    for (idx, (xp, yp)) in [(0, 1), (-1, 0), (1, 0)].iter().enumerate() {
        if idx > 0 {
            if map.contains_key(&(x + xp, y + 1)) || map.contains_key(&(x, y + 1)) {
                walk(map, visited, anim, max, x + xp, y + yp);
            }
        } else {
            walk(map, visited, anim, max, x + xp, y + yp);
        }
        if inside_basin(map, x, y) {
            map.insert((x, y), '~');
            anim.settle(x, y);
        }
    }
}

fn inside_basin(map: &mut HashMap<(i32, i32), char>, x: i32, y: i32) -> bool {
    let mut left_x = x;
    let mut right_x = x;
    let mut inside = true;
    loop {
        if !map.contains_key(&(left_x, y + 1)) || !map.contains_key(&(right_x, y + 1)) {
            inside = false;
            break;
        }
        if map.contains_key(&(left_x, y)) && map.contains_key(&(right_x, y)) {
            break;
        }
        if !map.contains_key(&(left_x, y)) {
            left_x -= 1;
        }
        if !map.contains_key(&(right_x, y)) {
            right_x += 1;
        }
    }
    return inside;
}
