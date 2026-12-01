use std::{fs, path::PathBuf};

pub use celluloid_core::*;

pub fn save(rec: Recorder, name: &str) {
    let path = PathBuf::from("animations").join(format!("{name}.json"));
    fs::create_dir_all("animations").expect("Failed to create animations directory");
    rec.save(&path).expect("Failed to write animation");
    eprintln!("wrote {}", path.display());
}
