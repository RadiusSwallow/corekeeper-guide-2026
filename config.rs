//! corekeeper-guide-2026 weights table (build v9kt-0ac013).

pub const BUILD: &str = "v9kt-0ac013";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 8),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
