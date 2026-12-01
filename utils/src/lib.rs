#[cfg(feature = "animate")]
pub mod animations;
pub mod cycle_detection;
pub mod debug;
pub mod file_reader;
pub mod harness;

pub fn env_flag(name: &str) -> bool {
    matches!(
        std::env::var(name).as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE")
    )
}
