use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D07;

#[derive(Clone)]
enum RelationKind {
    At,
    Between,
    From,
}

#[derive(Clone)]
struct Relation {
    id: String,
    kind: RelationKind,
    targets: Vec<String>,
    coords: Option<(i32, i32)>,
}

#[solution(2026, 7)]
impl Solve for D07 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let map = parse_map(input);
        let (x, y) = walk(&map, "SHOVEL".to_string()).unwrap();

        return Ok(format!("{},{}", x, y));
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let relations = parse(input);

        let (id_lookup, mut matrix) = build_matrix(relations);

        gaussian_elim(&mut matrix);

        let (mut x, mut y) = (0, 0);
        for row in matrix {
            if row[id_lookup["X"]] == 1.0 {
                x = row[row.len() - 2] as i64;
                y = row[row.len() - 1] as i64;
                break;
            }
        }

        return Ok(format!("{},{}", x, y));
    }
}

fn gaussian_elim(matrix: &mut [Vec<f64>]) {
    let mut row = 0;
    for col in 0..matrix[0].len() - 2 {
        let Some(found) = (row..matrix.len()).find(|&r| matrix[r][col] != 0.0) else {
            continue;
        };
        matrix.swap(row, found);

        let pivot = matrix[row][col];
        for v in matrix[row].iter_mut() {
            *v /= pivot;
        }

        let pivot_row = matrix[row].clone();
        for (r, other) in matrix.iter_mut().enumerate() {
            let k = other[col];
            if r == row || k == 0.0 {
                continue;
            }
            for (v, p) in other.iter_mut().zip(&pivot_row) {
                *v -= k * p;
            }
        }

        row += 1;
    }
}

fn build_matrix(relations: Vec<Relation>) -> (HashMap<String, usize>, Vec<Vec<f64>>) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for relation in &relations {
        if !seen.contains_key(&relation.id) {
            let next = seen.len();
            seen.insert(relation.id.clone(), next);
        }
        for target in &relation.targets {
            if !seen.contains_key(target) {
                let next = seen.len();
                seen.insert(target.clone(), next);
            }
        }
    }

    let n = seen.len();
    let mut rows: Vec<Vec<f64>> = vec![];
    for relation in &relations {
        let mut row = vec![0.0; n + 2];
        let id = seen[&relation.id];
        match relation.kind {
            RelationKind::At => {
                let (x, y) = relation.coords.unwrap();
                row[id] += 1.0;
                row[n] = x as f64;
                row[n + 1] = y as f64;
            }
            RelationKind::From => {
                let (dx, dy) = relation.coords.unwrap();
                row[id] += 1.0;
                row[seen[&relation.targets[0]]] -= 1.0;
                row[n] = dx as f64;
                row[n + 1] = dy as f64;
            }
            RelationKind::Between => {
                row[id] += 2.0;
                row[seen[&relation.targets[0]]] -= 1.0;
                row[seen[&relation.targets[1]]] -= 1.0;
            }
        }
        rows.push(row);
    }

    (seen, rows)
}

fn parse(input: Vec<String>) -> Vec<Relation> {
    let mut relations: Vec<Relation> = vec![];
    for line in input {
        let tokens: Vec<_> = line.split(" ").collect();
        let id = tokens[0].to_string();
        if tokens[2] == "between" {
            relations.push(Relation {
                id: id.clone(),
                kind: RelationKind::Between,
                targets: vec![tokens[3].to_string(), tokens[5].to_string()],
                coords: None,
            });
        }
        if tokens[2] == "at" {
            let coords: Vec<i32> = tokens[3]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            relations.push(Relation {
                id: id.clone(),
                kind: RelationKind::At,
                targets: vec![],
                coords: Some((coords[0], coords[1])),
            });
        }
        if tokens[3] == "from" {
            let coords: Vec<i32> = tokens[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            relations.push(Relation {
                id: id.clone(),
                kind: RelationKind::From,
                targets: vec![tokens[4].to_string()],
                coords: Some((coords[0], coords[1])),
            });
        }
    }
    relations
}

fn parse_map(input: Vec<String>) -> HashMap<String, Relation> {
    let mut map: HashMap<String, Relation> = HashMap::new();

    for line in input {
        let tokens: Vec<_> = line.split(" ").collect();
        let id = tokens[0].to_string();
        if tokens[2] == "between" {
            map.insert(
                id.clone(),
                Relation {
                    id: id.clone(),
                    kind: RelationKind::Between,
                    targets: vec![tokens[3].to_string(), tokens[5].to_string()],
                    coords: None,
                },
            );
        }
        if tokens[2] == "at" {
            let coords: Vec<i32> = tokens[3]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            map.insert(
                id.clone(),
                Relation {
                    id: id.clone(),
                    kind: RelationKind::At,
                    targets: vec![],
                    coords: Some((coords[0], coords[1])),
                },
            );
        }
        if tokens[3] == "from" {
            let coords: Vec<i32> = tokens[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            map.insert(
                id.clone(),
                Relation {
                    id: id.clone(),
                    kind: RelationKind::From,
                    targets: vec![tokens[4].to_string()],
                    coords: Some((coords[0], coords[1])),
                },
            );
        }
    }
    map
}

fn walk(map: &HashMap<String, Relation>, node: String) -> Option<(i32, i32)> {
    if !map.contains_key(&node) {
        return None;
    }
    let relation = &map[&node];
    match relation.kind {
        RelationKind::At => {
            return relation.coords;
        }
        RelationKind::From => {
            let (dx, dy) = relation.coords.unwrap();
            match walk(map, relation.targets[0].clone()) {
                Some((x, y)) => {
                    return Some((x + dx, y + dy));
                }
                None => {
                    return None;
                }
            }
        }
        RelationKind::Between => {
            let (x1, y1);
            match walk(map, relation.targets[0].clone()) {
                Some((x, y)) => (x1, y1) = (x, y),
                None => {
                    return None;
                }
            };
            let (x2, y2);
            match walk(map, relation.targets[1].clone()) {
                Some((x, y)) => (x2, y2) = (x, y),
                None => {
                    return None;
                }
            };

            let x = x1 - ((x1 - x2) / 2);
            let y = y1 - ((y1 - y2) / 2);

            return Some((x, y));
        }
    }
}
