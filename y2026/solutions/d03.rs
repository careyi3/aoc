use std::collections::{HashMap, HashSet};

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D03;

#[solution(2026, 3)]
impl Solve for D03 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut trees: HashMap<(i32, i32), bool> = HashMap::new();
        let mut max_x = 0;
        let mut max_y = 0;
        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                if char == '#' {
                    trees.insert((x as i32, y as i32), false);
                }
                if x > max_x {
                    max_x = x;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }
        let extent = if max_x > max_y { max_x } else { max_y };
        let mut squares = 0;
        for (x, y) in trees.clone().keys() {
            if trees[&(*x, *y)] {
                continue;
            }
            'extent: for i in 1..extent {
                let points = [
                    (*x + i as i32, *y),
                    (*x, *y + i as i32),
                    (*x + i as i32, *y + i as i32),
                ];
                let mut all_trees = true;
                for point in points {
                    if point.0 > max_x as i32 || point.1 > max_y as i32 {
                        break 'extent;
                    }
                    if !trees.contains_key(&point) {
                        all_trees = false;
                    }
                }
                if all_trees {
                    squares += 1;
                }
            }
            trees.insert((*x, *y), true);
        }

        return Ok(squares.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut trees: HashMap<(i32, i32), bool> = HashMap::new();
        let mut max_x = 0;
        let mut max_y = 0;
        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                if char == '#' {
                    trees.insert((x as i32, y as i32), false);
                }
                if x > max_x {
                    max_x = x;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }
        let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();
        for (x, y) in trees.clone().keys() {
            if trees[&(*x, *y)] {
                continue;
            }

            for dx in 0..=max_x as i32 - *x {
                for dy in 0..=*y {
                    if trees.contains_key(&(x + dx, y - dy)) && !(dx == 0 && dx == dy) {
                        let mut corners = [
                            (*x, *y),
                            (*x + dx, *y - dy),
                            (*x + dy, *y + dx),
                            (*x + dy + dx, *y + dx - dy),
                        ];

                        let mut all_trees = true;
                        for point in &corners[1..] {
                            if point.0 > max_x as i32
                                || point.1 > max_y as i32
                                || point.0 < 0
                                || point.1 < 0
                            {
                                all_trees = false;
                                break;
                            }
                            if !trees.contains_key(point) {
                                all_trees = false;
                            }
                        }
                        if all_trees {
                            corners.sort();
                            squares.insert(corners);
                        }
                    }
                }
            }

            trees.insert((*x, *y), true);
        }

        return Ok(squares.len().to_string());
    }
}
