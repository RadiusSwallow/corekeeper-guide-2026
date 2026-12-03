//! corekeeper-guide-2026 weights table (build v9kt-0ac013).

pub const BUILD: &str = "v9kt-0ac013";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 1),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
