//! geometry-dash-notes-2026 weights table (build evhy-b71c19).

pub const BUILD: &str = "evhy-b71c19";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 7),
    ("misc", 6),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 9esk-2478
