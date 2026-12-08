use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub fn digest<T: Hash>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

pub fn digest_map<K: Hash + Ord, V: Hash>(map: &HashMap<K, V>) -> u64 {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let mut h = DefaultHasher::new();
    entries.hash(&mut h);
    h.finish()
}

pub struct CycleDetector<K, V> {
    pub seen: HashMap<K, Vec<usize>>,
    pub values: Vec<V>,
    pub cycle_start: usize,
    pub cycle_length: usize,
    pub cycle_detected: bool,
}

impl<K: Hash + Eq + Clone, V: Default + Clone> Default for CycleDetector<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq + Clone, V: Default + Clone> CycleDetector<K, V> {
    pub fn push(&mut self, key: K, value: V) {
        self.values.push(value);

        if self.seen.contains_key(&key) {
            let entry = self.seen.get_mut(&key).unwrap();
            if entry.len() > 4 {
                self.cycle_detected = true;

                let mut cyc_len = 0;
                let mut cyc_start = 100_000;
                for occurrences in self.seen.values() {
                    if occurrences.len() <= 3 {
                        continue;
                    }
                    cyc_len += 1;
                    let min_idx = *occurrences.iter().min().unwrap();
                    if min_idx < cyc_start {
                        cyc_start = min_idx;
                    }
                }
                self.cycle_length = cyc_len;
                self.cycle_start = cyc_start;
            } else {
                entry.push(self.values.len() - 1);
            }
        } else {
            self.seen.insert(key, vec![self.values.len() - 1]);
        }
    }

    pub fn get(&mut self, n: usize) -> V {
        if !self.cycle_detected {
            return V::default();
        }

        let remainder = (n - 1 - self.cycle_start) % self.cycle_length;
        return self
            .values
            .get(self.cycle_start + remainder)
            .unwrap()
            .clone();
    }

    pub fn new() -> CycleDetector<K, V> {
        CycleDetector {
            seen: HashMap::new(),
            values: vec![],
            cycle_start: 0,
            cycle_length: 0,
            cycle_detected: false,
        }
    }
}
