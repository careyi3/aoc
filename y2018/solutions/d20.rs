use priority_queue::PriorityQueue;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use anyhow::Result;
use utils::{file_reader, harness::SolveResult};

pub struct D20;

impl SolveResult for D20 {
    fn part1(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_line(path);
        let dirs: Vec<char> = input.chars().collect();

        let mut coords_stack: Vec<(i32, i32)> = vec![];
        let mut map: HashMap<(i32, i32), i32> = HashMap::new();
        let mut pq: PriorityQueue<(i32, i32), Reverse<i32>> = PriorityQueue::new();
        let mut pointer = 0;

        let mut x = 0;
        let mut y = 0;
        while pointer < dirs.len() {
            if x == 0 && y == 0 {
                map.insert((x, y), 0);
                pq.push((x, y), Reverse(0));
            } else {
                map.insert((x, y), 10000000);
                pq.push((x, y), Reverse(10000000));
            }

            let char = dirs[pointer];
            match char {
                '(' => {
                    coords_stack.push((x, y));
                }
                '|' => {
                    x = coords_stack.last().unwrap().0;
                    y = coords_stack.last().unwrap().1;
                }
                ')' => {
                    let (last_x, last_y) = coords_stack.pop().unwrap();
                    x = last_x;
                    y = last_y;
                }
                'N' => {
                    map.insert((x, y + 1), 10000000);
                    pq.push((x, y + 1), Reverse(10000000));
                    y += 2;
                }
                'E' => {
                    map.insert((x + 1, y), 10000000);
                    pq.push((x + 1, y), Reverse(10000000));
                    x += 2;
                }
                'S' => {
                    map.insert((x, y - 1), 10000000);
                    pq.push((x, y - 1), Reverse(10000000));
                    y -= 2;
                }
                'W' => {
                    map.insert((x - 1, y), 10000000);
                    pq.push((x - 1, y), Reverse(10000000));
                    x -= 2;
                }
                _ => {}
            }
            pointer += 1;
        }

        while !pq.is_empty() {
            let ((x, y), dist) = pq.pop().unwrap();
            let dist_num = dist.0;
            map.insert((x, y), dist.0);
            for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let next_x = x + dir[0];
                let next_y = y + dir[1];
                let item = pq.get(&(next_x, next_y));
                match item {
                    Some(item) => {
                        if dist_num + 1 < item.1 .0 {
                            pq.change_priority(&(next_x, next_y), Reverse(dist_num + 1));
                        }
                    }
                    None => {}
                }
            }
        }

        let ans = map.values().max().unwrap();

        return Ok((ans / 2).to_string());
    }

    fn part2(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_line(path);
        let dirs: Vec<char> = input.chars().collect();

        let mut coords_stack: Vec<(i32, i32)> = vec![];
        let mut map: HashMap<(i32, i32), i32> = HashMap::new();
        let mut rooms: HashSet<(i32, i32)> = HashSet::new();
        let mut pq: PriorityQueue<(i32, i32), Reverse<i32>> = PriorityQueue::new();
        let mut pointer = 0;

        let mut x = 0;
        let mut y = 0;
        while pointer < dirs.len() {
            if x == 0 && y == 0 {
                map.insert((x, y), 0);
                pq.push((x, y), Reverse(0));
            } else {
                rooms.insert((x, y));
                map.insert((x, y), 10000000);
                pq.push((x, y), Reverse(10000000));
            }

            let char = dirs[pointer];
            match char {
                '(' => {
                    coords_stack.push((x, y));
                }
                '|' => {
                    x = coords_stack.last().unwrap().0;
                    y = coords_stack.last().unwrap().1;
                }
                ')' => {
                    let (last_x, last_y) = coords_stack.pop().unwrap();
                    x = last_x;
                    y = last_y;
                }
                'N' => {
                    map.insert((x, y + 1), 10000000);
                    pq.push((x, y + 1), Reverse(10000000));
                    y += 2;
                }
                'E' => {
                    map.insert((x + 1, y), 10000000);
                    pq.push((x + 1, y), Reverse(10000000));
                    x += 2;
                }
                'S' => {
                    map.insert((x, y - 1), 10000000);
                    pq.push((x, y - 1), Reverse(10000000));
                    y -= 2;
                }
                'W' => {
                    map.insert((x - 1, y), 10000000);
                    pq.push((x - 1, y), Reverse(10000000));
                    x -= 2;
                }
                _ => {}
            }
            pointer += 1;
        }

        while !pq.is_empty() {
            let ((x, y), dist) = pq.pop().unwrap();
            let dist_num = dist.0;
            map.insert((x, y), dist.0);
            for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let next_x = x + dir[0];
                let next_y = y + dir[1];
                let item = pq.get(&(next_x, next_y));
                match item {
                    Some(item) => {
                        if dist_num + 1 < item.1 .0 {
                            pq.change_priority(&(next_x, next_y), Reverse(dist_num + 1));
                        }
                    }
                    None => {}
                }
            }
        }

        let mut ans = 0;
        for (x, y) in rooms {
            let val = map.get(&(x, y)).unwrap();
            if (val / 2) >= 1000 {
                ans += 1;
            }
        }

        return Ok(ans.to_string());
    }
}
