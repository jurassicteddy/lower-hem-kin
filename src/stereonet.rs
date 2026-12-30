//! The stereonet widget. Drawing uses a 600 x 600 design space that is scaled
//! to the widget size.

use eframe::egui::{
    self, Align2, Color32, ColorImage, FontId, Pos2, Rect, Sense, Shape, Stroke, TextureHandle,
    TextureOptions, Ui, pos2, vec2,
};

use crate::data::Discontinuities;
use crate::geometry::{Line, Plane, Projection, cos, great_circle, norm360, pole_of, sin};
use crate::kinematics::{BasePlane, Mode, Slope, TopplingZone};

const SIZE: f64 = 600.0;
const CENTER: f64 = SIZE / 2.0;
const RADIUS: f64 = CENTER - 32.0;

const INK: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
pub const SLOPE_BLUE: Color32 = Color32::from_rgb(0x1d, 0x4e, 0xd8);
pub const ENVELOPE_PURPLE: Color32 = Color32::from_rgb(0x7c, 0x3a, 0xed);
pub const POLAR_CONE_GREEN: Color32 = Color32::from_rgb(0x05, 0x96, 0x69);
pub const PLANAR_CONE_TEAL: Color32 = Color32::from_rgb(0x0d, 0x94, 0x88);
pub const SLIP_LIMIT_BROWN: Color32 = Color32::from_rgb(0xb4, 0x53, 0x09);
pub const LIMIT_GRAY: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
pub const CRITICAL_RED: Color32 = Color32::from_rgb(0xdc, 0x26, 0x26);
pub const CRITICAL_CROSS: Color32 = Color32::from_rgb(0xb9, 0x1c, 0x1c);
pub const CRITICAL_ZONE: Color32 = Color32::from_rgb(248, 190, 180);
pub const ZONE_DIRECT: Color32 = Color32::from_rgb(247, 175, 165);
pub const ZONE_OUTSIDE: Color32 = Color32::from_rgb(251, 209, 160);
pub const ZONE_OBLIQUE: Color32 = Color32::from_rgb(250, 236, 150);
pub const BASE_SLIDES: Color32 = Color32::from_rgb(40, 80, 190);
pub const BASE_HOLDS: Color32 = Color32::from_rgb(110, 150, 225);

/// Everything that the net shows.
#[derive(Clone, Copy, PartialEq)]
pub struct NetSettings {
    pub slope: Slope,
    pub mode: Mode,
    pub projection: Projection,
    pub show_grid: bool,
}

#[derive(Default)]
pub struct Stereonet {
    /// Shaded zones, kept until the settings or the pixel size change.
    zones: Option<(NetSettings, usize, TextureHandle)>,
}

impl Stereonet {
    /// Draws the net and returns the orientation under the pointer.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        net: NetSettings,
        data: &Discontinuities,
    ) -> Option<String> {
        let side = ui.available_width().min(SIZE as f32);
        let (rect, response) = ui
            .vertical_centered(|ui| ui.allocate_exact_size(vec2(side, side), Sense::hover()))
            .inner;
        let painter = ui.painter_at(rect);
        let view = NetView {
            rect,
            projection: net.projection,
        };

        let pixels = (side * ui.ctx().pixels_per_point().min(2.0))
            .round()
            .max(1.0) as usize;
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(
            self.zone_texture(ui.ctx(), net, pixels).id(),
            rect,
            uv,
            Color32::WHITE,
        );

        view.draw_frame(&painter, net.show_grid);
        view.draw_criteria(&painter, net);
        view.draw_data(&painter, net, data);
        response.hover_pos().and_then(|at| view.readout(at))
    }

    fn zone_texture(
        &mut self,
        ctx: &egui::Context,
        net: NetSettings,
        pixels: usize,
    ) -> &TextureHandle {
        let stale = !matches!(&self.zones, Some((n, p, _)) if *n == net && *p == pixels);
        if stale {
            self.zones = None;
        }
        let (_, _, texture) = self.zones.get_or_insert_with(|| {
            let image = zone_image(net, pixels);
            let texture = ctx.load_texture("zones", image, TextureOptions::LINEAR);
            (net, pixels, texture)
        });
        texture
    }
}

fn zone_color(net: NetSettings, line: Line, on_stripe: bool) -> Option<Color32> {
    let slope = net.slope;
    let critical = |is_critical: bool| is_critical.then_some(CRITICAL_ZONE);
    match net.mode {
        Mode::Planar => critical(slope.is_planar_critical(line)),
        Mode::Wedge => critical(slope.is_wedge_critical(line)),
        Mode::Flexural => critical(slope.is_flexural_critical(line)),
        Mode::Direct | Mode::Oblique => {
            let stripe = slope
                .base_plane(line)
                .filter(|_| on_stripe)
                .map(|b| match b {
                    BasePlane::CanSlide => BASE_SLIDES,
                    BasePlane::NoSliding => BASE_HOLDS,
                });
            stripe.or_else(|| {
                slope.toppling_zone(line).map(|zone| match zone {
                    TopplingZone::Direct => ZONE_DIRECT,
                    TopplingZone::DirectOutsideLimits => ZONE_OUTSIDE,
                    TopplingZone::Oblique => ZONE_OBLIQUE,
                })
            })
        }
    }
}

fn zone_image(net: NetSettings, pixels: usize) -> ColorImage {
    let scale = pixels as f64 / SIZE;
    let center = pixels as f64 / 2.0;
    let radius = RADIUS * scale;
    let stripe_period = (7.0 * scale).round().max(1.0) as usize;
    let mut colors = vec![Color32::TRANSPARENT; pixels * pixels];
    for (index, pixel) in colors.iter_mut().enumerate() {
        let (px, py) = (index % pixels, index / pixels);
        let (dx, dy) = (px as f64 - center, py as f64 - center);
        let distance = dx.hypot(dy);
        if distance > radius {
            continue;
        }
        let line = Line {
            trend: norm360(dx.atan2(-dy).to_degrees()),
            plunge: net.projection.plunge_at(distance, radius),
        };
        let on_stripe = (((px + py) % stripe_period) as f64) < 1.3 * scale;
        *pixel = zone_color(net, line, on_stripe).unwrap_or(Color32::WHITE);
    }
    ColorImage::new([pixels, pixels], colors)
}

struct NetView {
    rect: Rect,
    projection: Projection,
}

impl NetView {
    fn scale(&self) -> f32 {
        self.rect.width() / SIZE as f32
    }

    /// Screen position of the point at `distance` from the center along `trend`.
    fn polar(&self, trend: f64, distance: f64) -> Pos2 {
        let x = CENTER + distance * sin(trend);
        let y = CENTER - distance * cos(trend);
        self.rect.min + vec2(x as f32, y as f32) * self.scale()
    }

    fn point(&self, line: Line) -> Pos2 {
        self.polar(line.trend, self.projection.radius_of(line.plunge, RADIUS))
    }

    fn stroke(&self, color: Color32, width: f32) -> Stroke {
        Stroke::new(width * self.scale(), color)
    }

    fn polyline(&self, painter: &egui::Painter, points: Vec<Pos2>, stroke: Stroke) {
        painter.add(Shape::line(points, stroke));
    }

    fn dashed(&self, painter: &egui::Painter, points: &[Pos2], stroke: Stroke, dash: [f32; 2]) {
        let [on, off] = dash.map(|d| d * self.scale());
        painter.extend(Shape::dashed_line(points, stroke, on, off));
    }

    fn small_circle(&self, plunge: f64) -> Vec<Pos2> {
        let distance = self.projection.radius_of(plunge, RADIUS);
        (0..=180)
            .map(|i| self.polar(f64::from(i) * 2.0, distance))
            .collect()
    }

    /// Line from the center (or from the opposite side) to the primitive circle.
    fn radial(&self, trend: f64, both_sides: bool) -> [Pos2; 2] {
        let start = if both_sides {
            self.polar(trend + 180.0, RADIUS)
        } else {
            self.polar(0.0, 0.0)
        };
        [start, self.polar(trend, RADIUS)]
    }

    /// Grid, primitive circle, ticks, compass letters and center cross.
    fn draw_frame(&self, painter: &egui::Painter, show_grid: bool) {
        if show_grid {
            let faint = self.stroke(Color32::from_black_alpha(26), 1.0);
            for plunge in (10..90).step_by(10) {
                self.polyline(painter, self.small_circle(f64::from(plunge)), faint);
            }
            for trend in (0..180).step_by(10) {
                painter.line_segment(self.radial(f64::from(trend), true), faint);
            }
        }
        let primitive = (0..=360)
            .map(|t| self.polar(f64::from(t), RADIUS))
            .collect();
        self.polyline(painter, primitive, self.stroke(INK, 1.5));
        let font = FontId::proportional(13.0 * self.scale());
        for (letter, trend) in [("N", 0.0), ("E", 90.0), ("S", 180.0), ("W", 270.0)] {
            let at = self.polar(trend, RADIUS + 16.0);
            painter.text(at, Align2::CENTER_CENTER, letter, font.clone(), INK);
        }
        for tick in (0..360).step_by(10) {
            let length = if tick % 90 == 0 { 9.0 } else { 5.0 };
            let trend = f64::from(tick);
            let ends = [
                self.polar(trend, RADIUS),
                self.polar(trend, RADIUS + length),
            ];
            painter.line_segment(ends, self.stroke(INK, 1.0));
        }
        for trend in [0.0, 90.0] {
            let ends = [self.polar(trend, 5.0), self.polar(trend + 180.0, 5.0)];
            painter.line_segment(ends, self.stroke(INK, 1.0));
        }
    }

    /// Slope plane, envelopes, cones and limits of the selected mode.
    fn draw_criteria(&self, painter: &egui::Painter, net: NetSettings) {
        let slope = net.slope;
        let azimuth = slope.dip_direction;
        let circle = |plane: Plane| -> Vec<Pos2> {
            great_circle(plane)
                .into_iter()
                .map(|l| self.point(l))
                .collect()
        };
        let slope_plane = Plane {
            dip: slope.dip,
            dip_direction: azimuth,
        };
        self.polyline(painter, circle(slope_plane), self.stroke(SLOPE_BLUE, 2.2));

        let limits = |center: f64, both_sides: bool| {
            for trend in [center + slope.lateral_limit, center - slope.lateral_limit] {
                let ends = self.radial(trend, both_sides);
                self.dashed(painter, &ends, self.stroke(LIMIT_GRAY, 1.4), [3.0, 3.0]);
            }
        };
        match net.mode {
            Mode::Planar => {
                // Daylight envelope: poles of the planes that dip with the apparent slope dip.
                let envelope: Vec<Pos2> = (0..=359)
                    .map(|i| azimuth - 89.9 + f64::from(i) * 0.5)
                    .map(|dip_direction| {
                        let dip = slope.apparent_dip(dip_direction).max(0.0);
                        self.point(pole_of(Plane { dip, dip_direction }))
                    })
                    .collect();
                let purple = self.stroke(ENVELOPE_PURPLE, 1.8);
                self.dashed(painter, &envelope, purple, [6.0, 4.0]);
                let cone = self.small_circle(90.0 - slope.friction);
                self.polyline(painter, cone, self.stroke(POLAR_CONE_GREEN, 1.8));
                limits(azimuth + 180.0, false);
            }
            Mode::Wedge => {
                let cone = self.small_circle(slope.friction);
                self.polyline(painter, cone, self.stroke(POLAR_CONE_GREEN, 1.8));
            }
            Mode::Flexural => {
                let slip_limit = Plane {
                    dip: (slope.dip - slope.friction).max(0.0),
                    dip_direction: azimuth,
                };
                let brown = self.stroke(SLIP_LIMIT_BROWN, 1.8);
                self.dashed(painter, &circle(slip_limit), brown, [6.0, 4.0]);
                limits(azimuth, false);
            }
            Mode::Direct | Mode::Oblique => {
                let polar = self.small_circle(90.0 - slope.friction);
                self.polyline(painter, polar, self.stroke(POLAR_CONE_GREEN, 1.6));
                let planar = self.small_circle(slope.friction);
                let teal = self.stroke(PLANAR_CONE_TEAL, 1.6);
                self.dashed(painter, &planar, teal, [2.0, 3.0]);
                limits(azimuth, true);
            }
        }
        // Slope dip direction marker.
        let marker = [
            self.point(Line {
                trend: azimuth,
                plunge: slope.dip,
            }),
            self.polar(azimuth, RADIUS),
        ];
        self.dashed(painter, &marker, self.stroke(SLOPE_BLUE, 1.0), [1.0, 3.0]);
    }

    fn draw_data(&self, painter: &egui::Painter, net: NetSettings, data: &Discontinuities) {
        let scale = self.scale();
        if net.mode.shows_intersections() {
            let dim = Color32::from_rgba_unmultiplied(0x6b, 0x72, 0x80, 0xaa);
            for &line in &data.intersections {
                let stroke = if net.slope.is_intersection_critical(net.mode, line) {
                    self.stroke(CRITICAL_CROSS, 1.6)
                } else {
                    self.stroke(dim, 1.0)
                };
                let at = self.point(line);
                for arm in [vec2(2.6, 2.6), vec2(2.6, -2.6)] {
                    painter.line_segment([at - arm * scale, at + arm * scale], stroke);
                }
            }
        }
        if net.mode.shows_poles() {
            for &pole in &data.poles {
                let fill = if net.slope.is_pole_critical(net.mode, pole) {
                    CRITICAL_RED
                } else {
                    Color32::from_rgb(0x11, 0x11, 0x11)
                };
                let outline = self.stroke(Color32::WHITE, 1.2);
                painter.circle(self.point(pole), 4.0 * scale, fill, outline);
            }
        }
    }

    fn readout(&self, at: Pos2) -> Option<String> {
        let offset = (at - self.rect.min) / self.scale();
        let (dx, dy) = (f64::from(offset.x) - CENTER, f64::from(offset.y) - CENTER);
        let distance = dx.hypot(dy);
        (distance <= RADIUS).then(|| {
            let trend = norm360(dx.atan2(-dy).to_degrees());
            let plunge = self.projection.plunge_at(distance, RADIUS);
            format!(
                "Line: plunge {plunge:.0}°, trend {trend:.0}°   |   as a pole: plane dip {:.0}° / dip dir {:03.0}°",
                90.0 - plunge,
                norm360(trend + 180.0)
            )
        })
    }
}
