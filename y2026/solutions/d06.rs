use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D06;

const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[solution(2026, 6)]
impl Solve for D06 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut connections: HashMap<String, Vec<String>> = HashMap::new();
        for line in input {
            let (id, target) = line.split_once("-").unwrap();
            let targets: Vec<String> = target.split(",").map(|x| x.to_string()).collect();
            connections
                .entry(id.to_string())
                .and_modify(|x| x.extend_from_slice(&targets))
                .or_insert(targets.clone());
            for target in targets {
                connections
                    .entry(target)
                    .and_modify(|x| x.push(id.to_string()))
                    .or_insert(vec![id.to_string()]);
            }
        }

        let mut id = "".to_string();
        for connection in &connections {
            if connection.1.len() == 2 {
                id = connection.0.clone();
                break;
            }
        }

        let mut map = HashMap::new();

        walk(&connections, &mut map, id, None, (0, 0), 0);

        let mut x_max = 0;
        let mut y_max = 0;
        let mut transpose = HashMap::new();
        for (id, (x, y)) in map {
            if x > x_max {
                x_max = x;
            }
            if y > y_max {
                y_max = y;
            }
            transpose.insert((x, y), id);
        }

        let ans = &transpose[&(x_max / 2, y_max / 2)];

        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut connections: HashMap<String, Vec<String>> = HashMap::new();
        for line in input {
            let (id, target) = line.split_once("-").unwrap();
            let targets: Vec<String> = target.split(",").map(|x| x.to_string()).collect();
            connections
                .entry(id.to_string())
                .and_modify(|x| x.extend_from_slice(&targets))
                .or_insert(targets.clone());
            for target in targets {
                connections
                    .entry(target)
                    .and_modify(|x| x.push(id.to_string()))
                    .or_insert(vec![id.to_string()]);
            }
        }

        let mut id = "".to_string();
        for connection in &connections {
            if connection.1.len() == 2 {
                id = connection.0.clone();
                break;
            }
        }

        let mut map = HashMap::new();

        walk(&connections, &mut map, id, None, (0, 0), 0);

        let p = [map["1"], map["2"], map["3"]];
        let q: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];

        let u1 = (p[1].0 - p[0].0, p[1].1 - p[0].1);
        let u2 = (p[2].0 - p[0].0, p[2].1 - p[0].1);
        let v1 = (q[1].0 - q[0].0, q[1].1 - q[0].1);
        let v2 = (q[2].0 - q[0].0, q[2].1 - q[0].1);

        let det = u1.0 * u2.1 - u2.0 * u1.1;
        let m = [
            [
                (v1.0 * u2.1 - v2.0 * u1.1) / det,
                (v2.0 * u1.0 - v1.0 * u2.0) / det,
            ],
            [
                (v1.1 * u2.1 - v2.1 * u1.1) / det,
                (v2.1 * u1.0 - v1.1 * u2.0) / det,
            ],
        ];

        let t = (
            q[0].0 - (m[0][0] * p[0].0 + m[0][1] * p[0].1),
            q[0].1 - (m[1][0] * p[0].0 + m[1][1] * p[0].1),
        );

        let transform = |(x, y): (i32, i32)| -> (i32, i32) {
            (
                m[0][0] * x + m[0][1] * y + t.0,
                m[1][0] * x + m[1][1] * y + t.1,
            )
        };

        let (x, y) = transform(map["2026"]);

        return Ok(format!("{},{}", x, y));
    }
}

fn walk(
    connections: &HashMap<String, Vec<String>>,
    map: &mut HashMap<String, (i32, i32)>,
    id: String,
    prev: Option<String>,
    coords: (i32, i32),
    dir: usize,
) {
    if map.contains_key(&id) {
        return;
    }

    let mut new_dir = dir;
    if unvisited_connections(connections, map, &id) == 1 {
        new_dir = (dir + 1) % 4;
    }
    map.insert(id.clone(), coords);

    match neighbour_unvisited_connections(connections, map, &id, &prev).first() {
        Some((nid, _i)) => {
            let new_coords = (coords.0 + DIRS[new_dir].0, coords.1 + DIRS[new_dir].1);
            walk(
                connections,
                map,
                nid.clone(),
                Some(id.clone()),
                new_coords,
                new_dir,
            );
        }
        None => {
            return;
        }
    }
}

fn neighbour_unvisited_connections(
    connections: &HashMap<String, Vec<String>>,
    map: &HashMap<String, (i32, i32)>,
    id: &String,
    prev: &Option<String>,
) -> Vec<(String, i32)> {
    let mut neighbour_counts = vec![];
    for neighbour in &connections[id] {
        if map.contains_key(neighbour) {
            continue;
        }
        let mut count = 0;
        for neighbour_connection in &connections[neighbour] {
            if map.contains_key(neighbour_connection) {
                continue;
            }
            count += 1;
        }
        neighbour_counts.push((neighbour.clone(), count));
    }
    neighbour_counts.sort_by_key(|x| (x.1, shares_neighbour(connections, &x.0, id, prev)));
    neighbour_counts
}

fn shares_neighbour(
    connections: &HashMap<String, Vec<String>>,
    candidate: &String,
    id: &String,
    prev: &Option<String>,
) -> bool {
    match prev {
        Some(p) => connections[candidate]
            .iter()
            .any(|n| n != id && connections[p].contains(n)),
        None => false,
    }
}

fn unvisited_connections(
    connections: &HashMap<String, Vec<String>>,
    map: &HashMap<String, (i32, i32)>,
    id: &String,
) -> i32 {
    let mut count = 0;
    for connections in &connections[id] {
        if map.contains_key(connections) {
            continue;
        }
        count += 1;
    }
    count
}
