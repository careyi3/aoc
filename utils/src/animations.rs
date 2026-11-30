use std::{fs, path::PathBuf};

pub use celluloid_core::{Grid, Recorder};

pub fn save(rec: Recorder, name: &str) {
    let path = PathBuf::from("animations").join(format!("{name}.json"));
    fs::create_dir_all(path.parent().unwrap()).expect("Failed to create animations directory");
    rec.save(&path).expect("Failed to write animation");
}
