use priority_queue::PriorityQueue;
use std::cmp::Reverse;
use std::collections::{HashMap, VecDeque};

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D12;

const DIRS: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

const DEPTH: i32 = 9;

type Cache = HashMap<(String, i32, usize, usize), Option<i64>>;
type Node = ((i32, i32), usize);

struct Room {
    x_max: i32,
    y_max: i32,
    mundane_map: HashMap<(i32, i32), bool>,
    recursive_map: HashMap<(i32, i32), String>,
    cache: HashMap<(usize, usize), Option<i64>>,
}

impl Room {
    fn djikstra(&mut self, start_dir: usize, exit_dir: usize) -> Option<i64> {
        if self.cache.contains_key(&(start_dir, exit_dir)) {
            return self.cache[&(start_dir, exit_dir)];
        }

        let start = self.door(start_dir);
        let target = self.door(exit_dir);
        let mut dists: HashMap<(i32, i32), i64> = HashMap::new();
        let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
        dists.insert(start, 0);
        queue.push_back(start);
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in DIRS {
                let next = (x + dx, y + dy);
                if self.mundane_map.get(&next) == Some(&true) && !dists.contains_key(&next) {
                    dists.insert(next, dists[&(x, y)] + 1);
                    queue.push_back(next);
                }
            }
        }

        let dist = dists.get(&target).copied();
        self.cache.insert((start_dir, exit_dir), dist);
        return dist;
    }

    fn door(&self, dir: usize) -> (i32, i32) {
        let mid_x = self.x_max / 2;
        let mid_y = self.y_max / 2;
        return (mid_x + DIRS[dir].0 * mid_x, mid_y + DIRS[dir].1 * mid_y);
    }
}

#[solution(2026, 12)]
impl Solve for D12 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut rooms = parse(input);

        let ans = walk(&mut rooms, &mut HashMap::new(), "T".to_string(), 0, 2, 0).unwrap();

        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }
}

fn walk(
    map: &mut HashMap<String, Room>,
    cache: &mut Cache,
    id: String,
    start_dir: usize,
    end_dir: usize,
    depth: i32,
) -> Option<i64> {
    if depth == DEPTH {
        return map.get_mut(&id).unwrap().djikstra(start_dir, end_dir);
    }
    let key = (id.clone(), depth, start_dir, end_dir);
    if cache.contains_key(&key) {
        return cache[&key];
    }

    let room = &map[&id];
    let recursive_map = room.recursive_map.clone();
    let start = (room.door(start_dir), start_dir);
    let target = (room.door(end_dir), end_dir);

    let mut dists: HashMap<Node, i64> = HashMap::new();
    let mut pq: PriorityQueue<Node, Reverse<i64>> = PriorityQueue::new();
    dists.insert(start, 0);
    pq.push(start, Reverse(0));
    while let Some(((pos, dir), dist)) = pq.pop() {
        if (pos, dir) == target {
            break;
        }
        let mut nexts: Vec<(Node, i64)> = vec![];
        let next_pos = (pos.0 + DIRS[dir].0, pos.1 + DIRS[dir].1);
        if recursive_map.contains_key(&next_pos) {
            nexts.push(((next_pos, (dir + 2) % 4), dist.0 + 1));
        }
        for next_dir in 0..4 {
            if next_dir == dir {
                continue;
            }
            let cell = recursive_map[&pos].clone();
            if let Some(cross) = walk(map, cache, cell, dir, next_dir, depth + 1) {
                nexts.push(((pos, next_dir), dist.0 + cross));
            }
        }
        for (next, next_dist) in nexts {
            if next_dist < *dists.get(&next).unwrap_or(&i64::MAX) {
                dists.insert(next, next_dist);
                pq.push(next, Reverse(next_dist));
            }
        }
    }

    let dist = dists.get(&target).copied();
    cache.insert(key, dist);
    return dist;
}

fn parse(input: Vec<String>) -> HashMap<String, Room> {
    let mut rooms: HashMap<String, Room> = HashMap::new();

    let mut id: String = "".to_string();
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut mundane_map: HashMap<(i32, i32), bool> = HashMap::new();
    let mut recursive_map: HashMap<(i32, i32), String> = HashMap::new();
    let mut idx = 0;
    for line in input {
        if line.is_empty() {
            if idx == 2 {
                rooms.insert(
                    id.clone(),
                    Room {
                        x_max: x,
                        y_max: y,
                        mundane_map: mundane_map.clone(),
                        recursive_map: recursive_map.clone(),
                        cache: HashMap::new(),
                    },
                );
            }
            idx += 1;
            y = 0;
            continue;
        }
        if line.starts_with("Room") {
            idx = 0;
            x = 0;
            y = 0;
            let tokens: Vec<&str> = line.split("\"").collect();
            id = tokens[1].to_string();
            mundane_map = HashMap::new();
            recursive_map = HashMap::new();
            continue;
        }
        x = 0;
        if idx == 1 {
            for c in line.chars() {
                recursive_map.insert((x, y), c.to_string());
                x += 1;
            }
            y += 1;
        }
        if idx == 2 {
            for c in line.chars() {
                if c == '#' {
                    mundane_map.insert((x, y), false);
                } else {
                    mundane_map.insert((x, y), true);
                }
                x += 1;
            }
            y += 1;
        }
    }

    return rooms;
}
