//! Application state and layout.

use eframe::egui::{
    self, Align, Color32, CornerRadius, RichText, Sense, Stroke, TextFormat, Ui, text::LayoutJob,
    vec2,
};

use crate::data::{Discontinuities, example_text};
use crate::geometry::Projection;
use crate::kinematics::{BasePlane, Mode, Slope, TopplingZone};
use crate::scene::Camera;
use crate::stereonet::{self as net, NetSettings, Stereonet};
use crate::{text, view};

const SIDEBAR_WIDTH: f32 = 300.0;
/// Below this window width the sidebar moves above the plots.
const NARROW_WIDTH: f32 = 900.0;
/// Below this width the two plots are stacked.
const STACKED_PLOTS_WIDTH: f32 = 880.0;

pub struct KinematicApp {
    pub settings: NetSettings,
    camera: Camera,
    input: String,
    data: Discontinuities,
    stereonet: Stereonet,
}

impl Default for KinematicApp {
    fn default() -> Self {
        let input = example_text();
        KinematicApp {
            settings: NetSettings {
                slope: Slope::default(),
                mode: Mode::Planar,
                projection: Projection::EqualArea,
                show_grid: true,
            },
            camera: Camera::default(),
            data: Discontinuities::parse(&input),
            input,
            stereonet: Stereonet::default(),
        }
    }
}

impl KinematicApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Light);
        Self::default()
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Kinematic Analysis: Stereonet & Block Diagram");
            ui.add_space(16.0);
            for mode in Mode::ALL {
                ui.selectable_value(&mut self.settings.mode, mode, mode.title());
            }
        });
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        card(ui, "Slope & strength", |ui| self.controls(ui));
        card(ui, "Discontinuities", |ui| self.discontinuities(ui));
        card(ui, "Results", |ui| self.results(ui));
    }

    fn controls(&mut self, ui: &mut Ui) {
        let slope = &mut self.settings.slope;
        angle_control(ui, "Slope dip ψf (°)", &mut slope.dip, 10.0..=89.0);
        help(ui, "What is slope dip?", text::SLOPE_DIP);
        angle_control(
            ui,
            "Slope dip direction αf (°)",
            &mut slope.dip_direction,
            0.0..=359.0,
        );
        help(
            ui,
            "What is slope dip direction?",
            text::SLOPE_DIP_DIRECTION,
        );
        angle_control(ui, "Friction angle φ (°)", &mut slope.friction, 0.0..=60.0);
        help(ui, "What is friction angle?", text::FRICTION);
        angle_control(
            ui,
            "Lateral limits ± (°)",
            &mut slope.lateral_limit,
            5.0..=45.0,
        );
        help(ui, "What are lateral limits?", text::LATERAL_LIMITS);

        ui.label(RichText::new("Projection (lower hemisphere)").strong());
        ui.horizontal(|ui| {
            let projection = &mut self.settings.projection;
            ui.selectable_value(projection, Projection::EqualArea, "Equal area");
            ui.selectable_value(projection, Projection::EqualAngle, "Equal angle");
        });
        ui.checkbox(&mut self.settings.show_grid, "Show polar grid (10°)");
    }

    fn discontinuities(&mut self, ui: &mut Ui) {
        let format_hint = markup(ui, text::DATA_FORMAT);
        egui::ScrollArea::vertical()
            .id_salt("input")
            .max_height(150.0)
            .show(ui, |ui| {
                let editor = egui::TextEdit::multiline(&mut self.input)
                    .code_editor()
                    .desired_rows(9)
                    .desired_width(f32::INFINITY);
                ui.add(editor).labelled_by(format_hint.id);
            });
        ui.horizontal(|ui| {
            let apply = ui.button("Update plot").clicked();
            let example = ui.button("Load example").clicked();
            let clear = ui.button("Clear").clicked();
            if example {
                self.input = example_text();
            }
            if clear {
                self.input.clear();
            }
            if apply || example || clear {
                self.data = Discontinuities::parse(&self.input);
            }
        });
        ui.label(RichText::new(self.data.summary()).small());
    }

    fn results(&self, ui: &mut Ui) {
        for line in result_lines(self.settings.slope, self.settings.mode, &self.data) {
            ui.label(line);
        }
    }

    fn plots(&mut self, ui: &mut Ui) {
        if ui.available_width() >= STACKED_PLOTS_WIDTH {
            ui.columns(2, |columns| {
                self.net_card(&mut columns[0]);
                self.block_card(&mut columns[1]);
            });
        } else {
            self.net_card(ui);
            self.block_card(ui);
        }
        self.criteria_card(ui);
    }

    fn net_card(&mut self, ui: &mut Ui) {
        let projection = match self.settings.projection {
            Projection::EqualArea => "equal area",
            Projection::EqualAngle => "equal angle",
        };
        let title = format!(
            "Stereonet: {} (lower hemisphere, {projection})",
            self.settings.mode.title()
        );
        card(ui, &title, |ui| {
            let readout = self.stereonet.show(ui, self.settings, &self.data);
            ui.vertical_centered(|ui| {
                let hint = "Move over the stereonet to read orientations";
                ui.label(
                    RichText::new(readout.as_deref().unwrap_or(hint))
                        .monospace()
                        .small(),
                );
            });
            legend(ui, self.settings.mode);
        });
    }

    fn block_card(&mut self, ui: &mut Ui) {
        let mode = self.settings.mode;
        card(ui, &format!("Block diagram: {}", mode.title()), |ui| {
            view::block_diagram(ui, &mut self.camera, self.settings.slope, mode);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Drag to rotate · double-click to reset view").small());
            });
        });
    }

    fn criteria_card(&self, ui: &mut Ui) {
        card(ui, "Kinematic criteria for this mode", |ui| {
            let paragraphs = match self.settings.mode {
                Mode::Planar => text::PLANAR,
                Mode::Wedge => text::WEDGE,
                Mode::Flexural => text::FLEXURAL,
                Mode::Direct => text::DIRECT,
                Mode::Oblique => {
                    markup(ui, text::OBLIQUE_INTRO);
                    ui.add_space(6.0);
                    text::DIRECT
                }
            };
            for paragraph in paragraphs {
                markup(ui, paragraph);
                ui.add_space(6.0);
            }
            ui.label(RichText::new(text::DISCLAIMER).small().weak());
        });
    }
}

impl eframe::App for KinematicApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let is_narrow = ui.available_width() < NARROW_WIDTH;
        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(6.0);
            self.header(ui);
            ui.add_space(6.0);
        });
        if !is_narrow {
            egui::Panel::left("sidebar")
                .resizable(false)
                .default_size(SIDEBAR_WIDTH)
                .size_range(SIDEBAR_WIDTH..=SIDEBAR_WIDTH)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("sidebar")
                        .show(ui, |ui| self.sidebar(ui));
                });
        }
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("main")
                .auto_shrink(false)
                .show(ui, |ui| {
                    if is_narrow {
                        self.sidebar(ui);
                    }
                    self.plots(ui);
                });
        });
    }
}

/// Text of the result panel.
pub fn result_lines(slope: Slope, mode: Mode, data: &Discontinuities) -> Vec<String> {
    let percent = |count: usize, total: usize| match total {
        0 => String::new(),
        _ => format!(" ({}%)", (100.0 * count as f64 / total as f64).round()),
    };
    let poles = data.poles.len();
    let intersections = data.intersections.len();
    let critical_poles = || {
        let is_critical = |p: &&_| slope.is_pole_critical(mode, **p);
        data.poles.iter().filter(is_critical).count()
    };
    match mode {
        Mode::Planar | Mode::Flexural => {
            let count = critical_poles();
            let share = percent(count, poles);
            vec![format!("Critical poles: {count} / {poles}{share}")]
        }
        Mode::Wedge => {
            let count = data
                .intersections
                .iter()
                .filter(|&&l| slope.is_wedge_critical(l))
                .count();
            let share = percent(count, intersections);
            vec![format!(
                "Critical intersections: {count} / {intersections}{share}"
            )]
        }
        Mode::Direct | Mode::Oblique => {
            let zone_line = |label: &str, zone: TopplingZone| {
                let count = data
                    .intersections
                    .iter()
                    .filter(|&&l| slope.toppling_zone(l) == Some(zone))
                    .count();
                let share = percent(count, intersections);
                format!("Intersections, {label}: {count}{share}")
            };
            let base_line = |label: &str, kind: BasePlane| {
                let count = data
                    .poles
                    .iter()
                    .filter(|&&p| slope.base_plane(p) == Some(kind))
                    .count();
                format!("{label}: {count} / {poles}")
            };
            vec![
                zone_line("zone 1 (direct)", TopplingZone::Direct),
                zone_line("zone 2 (direct)", TopplingZone::DirectOutsideLimits),
                zone_line("zone 3 (oblique)", TopplingZone::Oblique),
                base_line("Base planes that can slide", BasePlane::CanSlide),
                base_line("Base planes, no sliding", BasePlane::NoSliding),
            ]
        }
    }
}

/// A framed section with a title.
fn card(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::group(ui.style())
        .fill(Color32::WHITE)
        .inner_margin(12)
        .corner_radius(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title.to_uppercase()).small().strong().weak());
            ui.add_space(6.0);
            add_contents(ui);
        });
    ui.add_space(8.0);
}

fn angle_control(ui: &mut Ui, label: &str, value: &mut f64, range: std::ops::RangeInclusive<f64>) {
    let name = ui.label(RichText::new(label).strong());
    ui.spacing_mut().slider_width = ui.available_width() - 70.0;
    ui.add(
        egui::Slider::new(value, range)
            .step_by(1.0)
            .fixed_decimals(0),
    )
    .labelled_by(name.id);
}

fn help(ui: &mut Ui, question: &str, answer: &str) {
    ui.collapsing(question, |ui| {
        markup(ui, answer);
    });
    ui.add_space(6.0);
}

/// A wrapped paragraph in which `**text**` is emphasized.
fn markup(ui: &mut Ui, paragraph: &str) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let plain = ui.visuals().text_color();
    let strong = ui.visuals().strong_text_color();
    let mut job = LayoutJob::default();
    for (i, part) in paragraph.split("**").enumerate() {
        let color = if i % 2 == 1 { strong } else { plain };
        let mut format = TextFormat::simple(font.clone(), color);
        format.valign = Align::Center;
        if i % 2 == 1 {
            format.background = Color32::from_rgb(0xee, 0xf3, 0xfc);
        }
        job.append(part, 0.0, format);
    }
    job.wrap.max_width = ui.available_width();
    ui.label(job)
}

#[derive(Clone, Copy)]
enum Symbol {
    Solid,
    Dashed,
    Area,
    Striped,
    Dot,
    Cross,
}

fn legend(ui: &mut Ui, mode: Mode) {
    use Symbol::*;
    let mut entries = vec![(Solid, net::SLOPE_BLUE, "Slope plane")];
    let critical_poles = [
        (Area, net::CRITICAL_ZONE, "Critical pole zone"),
        (Dot, net::CRITICAL_RED, "Critical pole"),
    ];
    match mode {
        Mode::Planar => {
            entries.extend([
                (Dashed, net::ENVELOPE_PURPLE, "Daylight envelope"),
                (Solid, net::POLAR_CONE_GREEN, "Polar friction cone"),
                (Dashed, net::LIMIT_GRAY, "Lateral limits"),
            ]);
            entries.extend(critical_poles);
        }
        Mode::Wedge => entries.extend([
            (Solid, net::POLAR_CONE_GREEN, "Planar friction cone"),
            (Area, net::CRITICAL_ZONE, "Critical intersection zone"),
            (Cross, net::CRITICAL_CROSS, "Critical intersection"),
        ]),
        Mode::Flexural => {
            entries.extend([
                (Dashed, net::SLIP_LIMIT_BROWN, "Slip limit plane"),
                (Dashed, net::LIMIT_GRAY, "Lateral limits"),
            ]);
            entries.extend(critical_poles);
        }
        Mode::Direct | Mode::Oblique => entries.extend([
            (Solid, net::POLAR_CONE_GREEN, "Polar friction cone"),
            (Dashed, net::PLANAR_CONE_TEAL, "Planar friction cone"),
            (Dashed, net::LIMIT_GRAY, "Lateral limits"),
            (Area, net::ZONE_DIRECT, "Intersection zone 1 (direct)"),
            (Area, net::ZONE_OUTSIDE, "Intersection zone 2 (direct)"),
            (Area, net::ZONE_OBLIQUE, "Intersection zone 3 (oblique)"),
            (
                Striped,
                net::BASE_SLIDES,
                "Base-plane poles: can slide (zone 1)",
            ),
            (
                Striped,
                net::BASE_HOLDS,
                "Base-plane poles: no sliding (zones 2 & 3)",
            ),
        ]),
    }
    ui.horizontal_wrapped(|ui| {
        for (symbol, color, label) in entries {
            legend_entry(ui, symbol, color, label);
        }
    });
}

/// One symbol with its label, allocated as one item so that the legend wraps.
fn legend_entry(ui: &mut Ui, symbol: Symbol, color: Color32, label: &str) {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let ink = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let size = vec2(22.0 + text.size().x, text.size().y.max(10.0));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let symbol_rect =
        egui::Rect::from_min_size(rect.left_center() - vec2(0.0, 5.0), vec2(16.0, 10.0));
    swatch(ui.painter(), symbol_rect, symbol, color);
    let text_at = rect.left_center() + vec2(22.0, -text.size().y / 2.0);
    ui.painter().galley(text_at, text, ink);
}

fn swatch(painter: &egui::Painter, rect: egui::Rect, symbol: Symbol, color: Color32) {
    let ends = [rect.left_center(), rect.right_center()];
    let stroke = Stroke::new(2.0, color);
    match symbol {
        Symbol::Solid => {
            painter.line_segment(ends, stroke);
        }
        Symbol::Dashed => painter.extend(egui::Shape::dashed_line(&ends, stroke, 4.0, 2.0)),
        Symbol::Area => {
            painter.rect_filled(rect, CornerRadius::ZERO, color);
        }
        Symbol::Striped => {
            for x in [0.0, 5.0, 10.0] {
                let from = rect.left_bottom() + vec2(x, 0.0);
                painter.line_segment([from, from + vec2(6.0, -10.0)], stroke);
            }
        }
        Symbol::Dot => {
            painter.circle_filled(rect.center(), 4.5, color);
        }
        Symbol::Cross => {
            for arm in [vec2(4.0, 4.0), vec2(4.0, -4.0)] {
                painter.line_segment([rect.center() - arm, rect.center() + arm], stroke);
            }
        }
    }
}
