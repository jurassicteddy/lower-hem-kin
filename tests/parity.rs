//! The Rust code must give the same results as the original JavaScript app.
//! The reference file comes from `tests/reference/make_reference.mjs`.

use lower_hem_kin::data::{Discontinuities, example_text};
use lower_hem_kin::geometry::Line;
use lower_hem_kin::kinematics::{BasePlane, Mode, Slope, TopplingZone};
use lower_hem_kin::scene::{Scene, build_scene};

const REFERENCE: &str = include_str!("reference/js_reference.txt");

/// Lines of the reference file that start with `key`, without the key.
fn entries(key: &str) -> impl Iterator<Item = &'static str> {
    REFERENCE
        .lines()
        .filter_map(move |l| l.strip_prefix(key)?.strip_prefix(' '))
}

fn slope_from(text: &str) -> Slope {
    let v: Vec<f64> = text.split(' ').map(|x| x.parse().unwrap()).collect();
    Slope {
        dip: v[0],
        dip_direction: v[1],
        friction: v[2],
        lateral_limit: v[3],
    }
}

fn result_code(slope: Slope, line: Line) -> String {
    let zone = match slope.toppling_zone(line) {
        None => 0,
        Some(TopplingZone::Direct) => 1,
        Some(TopplingZone::DirectOutsideLimits) => 2,
        Some(TopplingZone::Oblique) => 3,
    };
    let base = match slope.base_plane(line) {
        None => 0,
        Some(BasePlane::CanSlide) => 1,
        Some(BasePlane::NoSliding) => 2,
    };
    format!(
        "{}{}{}{zone}{base}",
        u8::from(slope.is_planar_critical(line)),
        u8::from(slope.is_wedge_critical(line)),
        u8::from(slope.is_flexural_critical(line)),
    )
}

fn assert_results(key: &str, lines: &[Line]) {
    for (slope, expected) in entries("slope").map(slope_from).zip(entries(key)) {
        let actual: Vec<String> = lines.iter().map(|&l| result_code(slope, l)).collect();
        assert_eq!(actual.join(" "), expected, "{key} for {slope:?}");
    }
}

#[test]
fn example_data_matches_the_original() {
    let expected: Vec<&str> = entries("example").collect();
    assert_eq!(example_text(), expected.join("\n"));
}

#[test]
fn pole_results_match_the_original() {
    assert_results("poles", &Discontinuities::parse(&example_text()).poles);
}

#[test]
fn intersection_results_match_the_original() {
    let data = Discontinuities::parse(&example_text());
    assert_results("inters", &data.intersections);
}

#[test]
fn zones_match_the_original_over_the_whole_net() {
    let mut grid = Vec::new();
    for t in 0..52 {
        for p in 0..30 {
            grid.push(Line {
                trend: 0.5 + 7.0 * f64::from(t),
                plunge: 0.5 + 3.0 * f64::from(p),
            });
        }
    }
    assert_results("grid", &grid);
}

fn describe(scene: &Scene) -> Vec<String> {
    let join = |v: &[f64]| {
        let text: Vec<String> = v
            .iter()
            .map(|&x| format!("{:.6}", if x.abs() < 5e-7 { 0.0 } else { x }))
            .collect();
        text.join(" ")
    };
    let solids = scene
        .solids
        .iter()
        .map(|s| format!("solid {}", join(s.vertices.as_flattened())));
    let arrows = scene
        .arrows
        .iter()
        .map(|a| format!("arrow {}", join([a.from, a.to].as_flattened())));
    let labels = scene
        .labels
        .iter()
        .map(|l| format!("label {} {}", join(&l.at), l.text));
    solids.chain(arrows).chain(labels).collect()
}

#[test]
fn block_diagrams_match_the_original() {
    let mut slope = Slope::default();
    let mut expected: Vec<&str> = Vec::new();
    let mut mode = None;
    let mut compared = 0;
    // A trailing "slope" line makes the loop compare the last scene.
    for line in REFERENCE.lines().chain(["slope 60 180 30 20"]) {
        let (key, rest) = line.split_once(' ').unwrap();
        match key {
            "solid" | "arrow" | "label" => expected.push(line),
            "scene" | "slope" => {
                if let Some(mode) = mode.take() {
                    let actual = describe(&build_scene(slope, mode));
                    assert_eq!(actual, expected, "{mode:?} for {slope:?}");
                    compared += 1;
                }
                expected.clear();
                if key == "slope" {
                    slope = slope_from(rest);
                } else {
                    mode = Mode::ALL
                        .into_iter()
                        .find(|m| m.title().to_lowercase().starts_with(rest));
                }
            }
            _ => {}
        }
    }
    assert_eq!(compared, 25);
}

#[test]
fn parser_ignores_comments_and_bad_lines() {
    let data = Discontinuities::parse("# header\n45 175\n\n95 10\nabc\n30, 400 # note");
    assert_eq!(
        data.summary(),
        "2 planes · 1 intersections · 2 line(s) ignored"
    );
}
