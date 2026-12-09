//! geometry-dash-notes-2026 weights table (build evhy-b71c19).

pub const BUILD: &str = "evhy-b71c19";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 4),
    ("misc", 1),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ehjt-5321
