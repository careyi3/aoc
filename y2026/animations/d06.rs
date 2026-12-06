use std::collections::HashMap;

use anyhow::Result;
use utils::{
    animations::{self, Graph, Grid, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d06::D06;

const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const DIR_NAMES: [&str; 4] = ["right", "down", "left", "up"];
const DETAIL_LIMIT: usize = 100;
const KNOWN: [(&str, P); 3] = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
const TARGET: &str = "2026";

type P = (i32, i32);

pub struct A06;

#[animation(2026, 6)]
impl Solve for A06 {
    fn part1(input: String, path: &str) -> Result<String> {
        let mut scene = Scene::new(path, 1);
        scene.walk();
        scene.middle();
        scene.finish();
        D06::part1(input, path)
    }

    fn part2(input: String, path: &str) -> Result<String> {
        let mut scene = Scene::new(path, 2);
        scene.walk();
        scene.transform();
        scene.finish();
        D06::part2(input, path)
    }
}

struct Candidate {
    id: String,
    unvisited: i32,
    shares: bool,
}

struct Scene {
    rec: Recorder,
    graph: Graph,
    grid: Grid,
    part: u8,
    connections: HashMap<String, Vec<String>>,
    map: HashMap<String, P>,
    highlighted: Vec<String>,
    detailed: bool,
}

impl Scene {
    fn new(path: &str, part: u8) -> Self {
        let mut connections: HashMap<String, Vec<String>> = HashMap::new();
        for line in file_reader::read_lines(path) {
            let (id, targets) = line.split_once('-').unwrap();
            for target in targets.split(',') {
                connections
                    .entry(id.to_string())
                    .or_default()
                    .push(target.to_string());
                connections
                    .entry(target.to_string())
                    .or_default()
                    .push(id.to_string());
            }
        }

        let total = connections.len();
        let size = (total as f64).sqrt().round() as usize;
        let detailed = total <= DETAIL_LIMIT;

        let mut rec = Recorder::new(format!("2026 Day 6 Part {part}"));
        rec.frame_delay(if detailed { 600.0 } else { 15.0 });

        let graph = rec.graph("wires", false);
        rec.state(graph, "current", "#ffd60a")
            .state(graph, "candidate", "#f77f00")
            .state(graph, "placed", "#2d6a4f")
            .state(graph, "walked", "#00e5ff")
            .state(graph, "highlight", "#ff3df2");
        let mut ids: Vec<&String> = connections.keys().collect();
        ids.sort();
        for a in ids {
            for b in &connections[a] {
                if a < b {
                    rec.edge(graph, a, b);
                }
            }
        }

        let grid = rec.grid("lights", size, size);
        rec.state(grid, "current", "#ffd60a")
            .state(grid, "placed", "#2d6a4f")
            .state(grid, "highlight", "#ff3df2")
            .state(grid, "known", "#c77dff");
        rec.line_color(grid, "walk", "#00e5ff");
        rec.marker_color(graph, "at", "#ffd60a");

        rec.var("placed", format!("0/{total}"));
        rec.var("heading", DIR_NAMES[0]);
        rec.var("turns", 0);
        rec.bookmark("Tangled wires");
        rec.frame(format!("{total} lights, wired up in a tangle"));

        Self {
            rec,
            graph,
            grid,
            part,
            connections,
            map: HashMap::new(),
            highlighted: Vec::new(),
            detailed,
        }
    }

    fn unvisited(&self, id: &String) -> i32 {
        self.connections[id]
            .iter()
            .filter(|n| !self.map.contains_key(*n))
            .count() as i32
    }

    fn shares_neighbour(&self, candidate: &String, id: &String, prev: &Option<String>) -> bool {
        match prev {
            Some(p) => self.connections[candidate]
                .iter()
                .any(|n| n != id && self.connections[p].contains(n)),
            None => false,
        }
    }

    fn candidates(&self, id: &String, prev: &Option<String>) -> Vec<Candidate> {
        let mut candidates: Vec<Candidate> = self.connections[id]
            .iter()
            .filter(|n| !self.map.contains_key(*n))
            .map(|n| Candidate {
                id: n.clone(),
                unvisited: self.unvisited(n),
                shares: self.shares_neighbour(n, id, prev),
            })
            .collect();
        candidates.sort_by_key(|c| (c.unvisited, c.shares));
        candidates
    }

    fn walk(&mut self) {
        let mut start: Vec<&String> = self
            .connections
            .iter()
            .filter(|(_, targets)| targets.len() == 2)
            .map(|(id, _)| id)
            .collect();
        start.sort();
        let mut id = start[0].clone();
        let mut prev: Option<String> = None;
        let mut coords: P = (0, 0);
        let mut dir = 0;
        let mut turns = 0;

        loop {
            let mut new_dir = dir;
            let turned = self.unvisited(&id) == 1;
            if turned {
                new_dir = (dir + 1) % 4;
                turns += 1;
            }
            self.map.insert(id.clone(), coords);
            self.place(&id, coords, &prev);
            self.rec.var("heading", DIR_NAMES[new_dir]);
            self.rec.var("turns", turns);

            let candidates = self.candidates(&id, &prev);
            if turned && new_dir == 0 {
                self.rec.bookmark(format!("Ring {}", turns / 4 + 1));
            }
            let message = self.describe(&id, coords, &candidates, turned, new_dir);
            self.rec.frame(message);

            match candidates.first() {
                Some(next) => {
                    prev = Some(id);
                    id = next.id.clone();
                    coords = (coords.0 + DIRS[new_dir].0, coords.1 + DIRS[new_dir].1);
                    dir = new_dir;
                }
                None => break,
            }
        }
        self.clear_highlights();
        self.rec.hide_marker(self.graph, "at");
    }

    fn place(&mut self, id: &String, coords: P, prev: &Option<String>) {
        self.clear_highlights();
        if let Some(p) = prev {
            let from = self.map[p];
            self.rec.set(self.graph, p, "placed");
            self.rec.set(self.grid, from, "placed");
            self.rec.set_edge(self.graph, p, id, "walked");
            self.rec.line(self.grid, from, coords, "walk");
        }
        self.rec.set(self.graph, id, "current");
        self.rec.marker(self.graph, "at", id);
        self.rec.set(self.grid, coords, "current");
        self.rec.label(self.grid, coords, id);
        self.rec.var(
            "placed",
            format!("{}/{}", self.map.len(), self.connections.len()),
        );
    }

    fn describe(
        &mut self,
        id: &String,
        coords: P,
        candidates: &[Candidate],
        turned: bool,
        dir: usize,
    ) -> String {
        let placed = format!("{id} at ({}, {})", coords.0, coords.1);
        if !self.detailed {
            return format!("Placed {placed}");
        }
        for c in candidates {
            self.rec.set(self.graph, &c.id, "candidate");
            self.highlighted.push(c.id.clone());
        }
        match candidates {
            [] => format!("Placed {placed}: no unvisited neighbours left, walk done"),
            [only] if turned => format!(
                "Placed {placed}: only 1 unvisited neighbour, turn {} to {}",
                DIR_NAMES[dir], only.id
            ),
            [only] => format!("Placed {placed}: carry on {} to {}", DIR_NAMES[dir], only.id),
            [first, second, ..]
                if first.unvisited == second.unvisited && first.shares == second.shares =>
            {
                format!(
                    "Placed {placed}: {} and {} tie on {} unvisited, either way round works from a corner, go {} to {}",
                    first.id, second.id, first.unvisited, DIR_NAMES[dir], first.id
                )
            }
            [first, second, ..] if first.unvisited == second.unvisited => format!(
                "Placed {placed}: {} and {} tie on {} unvisited, {} shares a wire with the last light so {} is straight ahead",
                first.id, second.id, first.unvisited, second.id, first.id
            ),
            [first, second, ..] => format!(
                "Placed {placed}: {} has {} unvisited vs {} for {}, carry on {} to {}",
                first.id, first.unvisited, second.unvisited, second.id, DIR_NAMES[dir], first.id
            ),
        }
    }

    fn clear_highlights(&mut self) {
        for h in std::mem::take(&mut self.highlighted) {
            if !self.map.contains_key(&h) {
                self.rec.set(self.graph, &h, "default");
            }
        }
    }

    fn middle(&mut self) {
        let max_x = self.map.values().map(|p| p.0).max().unwrap();
        let max_y = self.map.values().map(|p| p.1).max().unwrap();
        let mid = (max_x / 2, max_y / 2);
        let id = self.id_at(mid);
        self.rec.set(self.graph, &id, "highlight");
        self.rec.set(self.grid, mid, "highlight");
        self.rec.bookmark("Middle");
        self.rec.frame(format!("Middle light is {id}"));
    }

    fn transform(&mut self) {
        if KNOWN.iter().any(|(id, _)| !self.map.contains_key(*id)) || !self.map.contains_key(TARGET)
        {
            self.rec
                .frame(format!("No light {TARGET} here, nothing to transform"));
            return;
        }

        let p: Vec<P> = KNOWN.iter().map(|(id, _)| self.map[*id]).collect();
        let q: Vec<P> = KNOWN.iter().map(|(_, at)| *at).collect();
        for (i, (id, at)) in KNOWN.iter().enumerate() {
            self.rec.set(self.graph, id, "highlight");
            self.rec.set(self.grid, p[i], "known");
            self.rec.note(self.grid, p[i], format!("{},{}", at.0, at.1));
        }
        self.rec.bookmark("Known lights");
        self.rec
            .frame("Lights 1, 2 and 3 have known puzzle coordinates");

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
        self.rec.var("M", format!("{:?}", m));
        self.rec.var("t", format!("{:?}", t));
        self.rec.frame("Solve M and t from the three known lights");

        let at = self.map[TARGET];
        let (x, y) = (
            m[0][0] * at.0 + m[0][1] * at.1 + t.0,
            m[1][0] * at.0 + m[1][1] * at.1 + t.1,
        );
        self.rec.set(self.graph, TARGET, "highlight");
        self.rec.set(self.grid, at, "highlight");
        self.rec.note(self.grid, at, format!("{x},{y}"));
        self.rec.bookmark("Answer");
        self.rec.frame(format!("Light {TARGET} is at {x},{y}"));
    }

    fn id_at(&self, at: P) -> String {
        self.map
            .iter()
            .find(|(_, p)| **p == at)
            .map(|(id, _)| id.clone())
            .unwrap()
    }

    fn finish(self) {
        animations::save(self.rec, &format!("2026_day_6_part_{}", self.part));
    }
}
