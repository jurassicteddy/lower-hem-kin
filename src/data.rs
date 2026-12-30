//! Discontinuity input: parsing and the example data set.

use crate::geometry::{Line, Plane, cross, length, line_of, norm360, pole_of, vector_of};

/// Planes read from the input text, with their poles and pairwise intersections.
#[derive(Default)]
pub struct Discontinuities {
    pub planes: Vec<Plane>,
    pub poles: Vec<Line>,
    pub intersections: Vec<Line>,
    pub ignored_lines: usize,
}

impl Discontinuities {
    /// Reads one `dip dipdirection` pair per line. `#` starts a comment.
    pub fn parse(text: &str) -> Self {
        let mut parsed = Self::default();
        for line in text.lines() {
            let content = line.split('#').next().unwrap_or("").trim();
            if content.is_empty() {
                continue;
            }
            match numbers_in(content)[..] {
                [dip, dip_direction, ..] if (0.0..=90.0).contains(&dip) => {
                    parsed.planes.push(Plane {
                        dip,
                        dip_direction: norm360(dip_direction),
                    });
                }
                _ => parsed.ignored_lines += 1,
            }
        }
        parsed.poles = parsed.planes.iter().map(|&p| pole_of(p)).collect();
        parsed.intersections = intersections(&parsed.poles);
        parsed
    }

    pub fn summary(&self) -> String {
        let mut summary = format!(
            "{} planes · {} intersections",
            self.planes.len(),
            self.intersections.len()
        );
        if self.ignored_lines > 0 {
            summary += &format!(" · {} line(s) ignored", self.ignored_lines);
        }
        summary
    }
}

fn intersections(poles: &[Line]) -> Vec<Line> {
    let normals: Vec<_> = poles.iter().map(|&p| vector_of(p)).collect();
    let mut lines = Vec::new();
    for (i, &first) in normals.iter().enumerate() {
        for &second in &normals[i + 1..] {
            let direction = cross(first, second);
            if length(direction) >= 0.05 {
                lines.push(line_of(direction)); // near-parallel pairs are skipped
            }
        }
    }
    lines
}

/// All numbers of the form `-?digits(.digits)?` in `text`.
fn numbers_in(text: &str) -> Vec<f64> {
    let bytes = text.as_bytes();
    let is_digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut numbers = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        if !(is_digit(start) || bytes[start] == b'-' && is_digit(start + 1)) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while is_digit(end) {
            end += 1;
        }
        if bytes.get(end) == Some(&b'.') && is_digit(end + 1) {
            end += 1;
            while is_digit(end) {
                end += 1;
            }
        }
        if let Ok(number) = text[start..end].parse() {
            numbers.push(number);
        }
        start = end;
    }
    numbers
}

/// Small seeded generator (mulberry32) so the example is the same on every run.
fn mulberry32(mut state: u32) -> impl FnMut() -> f64 {
    move || {
        state = state.wrapping_add(0x6D2B_79F5);
        let mut t = (state ^ (state >> 15)).wrapping_mul(state | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

pub fn example_text() -> String {
    // (dip, dip direction, number of planes)
    const SETS: [(f64, f64, usize); 6] = [
        (45.0, 175.0, 8),
        (78.0, 0.0, 8),
        (62.0, 130.0, 7),
        (58.0, 232.0, 7),
        (12.0, 185.0, 5),
        (84.0, 95.0, 5),
    ];
    let mut random = mulberry32(7);
    let mut lines = vec!["# dip  dipdir".to_owned()];
    for (dip, dip_direction, count) in SETS {
        for _ in 0..count {
            let dip = (dip + (random() - 0.5) * 14.0).clamp(1.0, 89.0);
            let dip_direction = norm360(dip_direction + (random() - 0.5) * 20.0);
            lines.push(format!("{dip:>3.0}  {dip_direction:>3.0}"));
        }
    }
    lines.join("\n")
}
