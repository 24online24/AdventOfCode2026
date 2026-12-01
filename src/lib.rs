use std::{fmt::Display, fs, time::Instant};

pub fn read_input(day: u8) -> String {
    let path = format!("inputs/day{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
}

pub fn run_part<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:?})", start.elapsed());
}
