use std::collections::HashSet;

use anyhow::Result;
use utils::{
    animations::{self, Grid, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d03::D03;

const DETAIL_LIMIT: usize = 400;

type P = (i32, i32);

pub struct A03;

#[animation(2026, 3)]
impl Solve for A03 {
    fn part1(input: String, path: &str) -> Result<String> {
        let mut scene = Scene::new(path, 1);
        let extent = scene.max_x.max(scene.max_y);
        for start @ (x, y) in scene.order() {
            let reach = (extent - 1)
                .min(scene.max_x - x)
                .min(scene.max_y - y)
                .max(0);
            scene.begin(start, (x, y), (x + reach, y + reach));
            for i in 1..extent {
                let corners = [(x, y), (x + i, y), (x + i, y + i), (x, y + i)];
                if !scene.in_bounds(&corners) {
                    scene.off_map(format!("Side {i} runs off the map"));
                    break;
                }
                if scene.check(&corners, format!("Side {i}")) {
                    scene.found(&corners);
                }
                scene.settle(&corners);
            }
            scene.end(start);
        }
        scene.finish();
        D03::part1(input, path)
    }

    fn part2(input: String, path: &str) -> Result<String> {
        let mut scene = Scene::new(path, 2);
        let mut squares: HashSet<[P; 4]> = HashSet::new();
        for start @ (x, y) in scene.order() {
            scene.begin(start, (x, 0), (scene.max_x, y));
            for dx in 0..=scene.max_x - x {
                for dy in 0..=y {
                    if !scene.is_tree((x + dx, y - dy)) || (dx == 0 && dx == dy) {
                        continue;
                    }
                    let corners = [
                        (x, y),
                        (x + dx, y - dy),
                        (x + dx + dy, y + dx - dy),
                        (x + dy, y + dx),
                    ];
                    if !scene.in_bounds(&corners) {
                        scene.off_map(format!("Side ({dx}, {}) runs off the map", -dy));
                        continue;
                    }
                    if scene.check(&corners, format!("Side ({dx}, {})", -dy)) {
                        let mut key = corners;
                        key.sort();
                        if squares.insert(key) {
                            scene.found(&corners);
                        } else {
                            scene.duplicate(&corners);
                        }
                    }
                    scene.settle(&corners);
                }
            }
            scene.end(start);
        }
        scene.finish();
        D03::part2(input, path)
    }
}

fn edge(a: P, b: P) -> (P, P) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

fn outline(corners: &[P; 4]) -> [(P, P); 4] {
    [
        edge(corners[0], corners[1]),
        edge(corners[1], corners[2]),
        edge(corners[2], corners[3]),
        edge(corners[3], corners[0]),
    ]
}

struct Scene {
    rec: Recorder,
    grid: Grid,
    part: u8,
    trees: HashSet<P>,
    done: HashSet<P>,
    current: Option<P>,
    max_x: i32,
    max_y: i32,
    detailed: bool,
    found_edges: HashSet<(P, P)>,
    picks: HashSet<P>,
    count: usize,
    duplicates: usize,
}

impl Scene {
    fn new(path: &str, part: u8) -> Self {
        let lines = file_reader::read_lines(path);
        let mut trees = HashSet::new();
        let mut max_x = 0;
        let mut max_y = 0;
        for (y, line) in lines.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    trees.insert((x as i32, y as i32));
                }
                max_x = max_x.max(x as i32);
                max_y = max_y.max(y as i32);
            }
        }

        let width = (max_x + 1) as usize;
        let height = (max_y + 1) as usize;
        let detailed = width * height <= DETAIL_LIMIT;

        let mut rec = Recorder::new(format!("2026 Day 3 Part {part}"));
        rec.frame_delay(if detailed { 400.0 } else { 30.0 });
        let grid = rec.grid("forest", width, height);
        rec.state(grid, "tree", "#52b788")
            .state(grid, "done", "#2d6a4f")
            .state(grid, "current", "#ffd60a")
            .state(grid, "hit", "#ffffff")
            .state(grid, "miss", "#ff3df2")
            .state(grid, "pick", "#c77dff");
        rec.line_color(grid, "search", "#f77f00")
            .line_color(grid, "candidate", "#ffd60a")
            .line_color(grid, "found", "#00e5ff")
            .line_color(grid, "duplicate", "#ff3df2");
        rec.set_all(grid, trees.iter().copied(), "tree");
        rec.var("squares", 0);
        if part == 2 {
            rec.var("duplicates", 0);
        }
        rec.frame("Start");

        Self {
            rec,
            grid,
            part,
            trees,
            done: HashSet::new(),
            current: None,
            max_x,
            max_y,
            detailed,
            found_edges: HashSet::new(),
            picks: HashSet::new(),
            count: 0,
            duplicates: 0,
        }
    }

    fn order(&self) -> Vec<P> {
        let mut order: Vec<P> = self.trees.iter().copied().collect();
        order.sort_by_key(|&(x, y)| (y, x));
        order
    }

    fn is_tree(&self, p: P) -> bool {
        self.trees.contains(&p)
    }

    fn in_bounds(&self, corners: &[P; 4]) -> bool {
        corners
            .iter()
            .all(|&(x, y)| x >= 0 && y >= 0 && x <= self.max_x && y <= self.max_y)
    }

    fn base_state(&self, p: P) -> &'static str {
        if Some(p) == self.current {
            "current"
        } else if self.picks.contains(&p) {
            "pick"
        } else if self.done.contains(&p) {
            "done"
        } else if self.trees.contains(&p) {
            "tree"
        } else {
            "empty"
        }
    }

    fn begin(&mut self, start: P, lo: P, hi: P) {
        self.found_edges.clear();
        self.rec.clear_all_lines(self.grid);
        let picked: Vec<P> = self.picks.drain().collect();
        for p in picked {
            let state = self.base_state(p);
            self.rec.set(self.grid, p, state);
        }

        let (x0, y0) = (lo.0 as f32 - 0.5, lo.1 as f32 - 0.5);
        let (x1, y1) = (hi.0 as f32 + 0.5, hi.1 as f32 + 0.5);
        self.rec.path(
            self.grid,
            [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)],
            "search",
        );

        self.current = Some(start);
        self.rec.set(self.grid, start, "current");
        if self.detailed {
            self.rec.bookmark(format!("Tree ({}, {})", start.0, start.1));
        }
    }

    fn end(&mut self, start: P) {
        self.current = None;
        self.done.insert(start);
        self.rec.set(self.grid, start, "done");
        self.rec
            .frame(format!("Tree ({}, {}) done: {} squares", start.0, start.1, self.count));
    }

    fn off_map(&mut self, message: String) {
        if self.detailed {
            self.rec.frame(message);
        }
    }

    fn check(&mut self, corners: &[P; 4], message: String) -> bool {
        let all_trees = corners[1..].iter().all(|p| self.trees.contains(p));
        if self.detailed {
            for (a, b) in outline(corners) {
                self.rec.line(self.grid, a, b, "candidate");
            }
            for &p in &corners[1..] {
                let state = if self.trees.contains(&p) { "hit" } else { "miss" };
                self.rec.set(self.grid, p, state);
            }
            self.rec.frame(message);
        }
        all_trees
    }

    fn found(&mut self, corners: &[P; 4]) {
        self.count += 1;
        for e in outline(corners) {
            self.found_edges.insert(e);
            self.rec.line(self.grid, e.0, e.1, "found");
        }
        self.picks.insert(corners[1]);
        self.rec.set(self.grid, corners[1], "pick");
        self.rec.var("squares", self.count);
        if self.detailed {
            self.rec.frame(format!("Square #{}", self.count));
        }
    }

    fn duplicate(&mut self, corners: &[P; 4]) {
        self.duplicates += 1;
        self.rec.var("duplicates", self.duplicates);
        if self.detailed {
            for (a, b) in outline(corners) {
                self.rec.line(self.grid, a, b, "duplicate");
            }
            self.rec.frame("Already in the set, skipped");
        }
    }

    fn settle(&mut self, corners: &[P; 4]) {
        if !self.detailed {
            return;
        }
        for &p in &corners[1..] {
            let state = self.base_state(p);
            self.rec.set(self.grid, p, state);
        }
        for e in outline(corners) {
            if self.found_edges.contains(&e) {
                self.rec.line(self.grid, e.0, e.1, "found");
            } else {
                self.rec.erase_line(self.grid, e.0, e.1);
            }
        }
    }

    fn finish(mut self) {
        self.rec.frame(format!("{} squares", self.count));
        animations::save(self.rec, &format!("2026_day_3_part_{}", self.part));
    }
}
