//! geometry-dash-notes-2026 weights table (build evhy-b71c19).

pub const BUILD: &str = "evhy-b71c19";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 7),
    ("misc", 2),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// xwd5-37ab
