//! The block diagram widget.

use eframe::egui::{Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::kinematics::{Mode, Slope};
use crate::scene::{Camera, build_scene, visible_polygons};
use crate::stereonet::SLOPE_BLUE;

const HEIGHT: f32 = 560.0;
/// Margin around the model, in model units.
const PADDING: f64 = 40.0;

/// Draws the block diagram. Drag rotates it; double-click resets the view.
pub fn block_diagram(ui: &mut Ui, camera: &mut Camera, slope: Slope, mode: Mode) {
    let size = vec2(ui.available_width(), HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    if response.double_clicked() {
        *camera = Camera::default();
    } else if response.dragged() {
        let delta = response.drag_delta();
        camera.yaw -= f64::from(delta.x) * 0.5;
        camera.elevation = (camera.elevation + f64::from(delta.y) * 0.4).clamp(2.0, 88.0);
    }

    let scene = build_scene(slope, mode);
    let polygons = visible_polygons(&scene, *camera);

    let mut min = [f64::MAX; 2];
    let mut max = [f64::MIN; 2];
    for point in polygons.iter().flat_map(|p| &p.points) {
        for axis in 0..2 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    let width = max[0] - min[0] + 2.0 * PADDING;
    let height = max[1] - min[1] + 2.0 * PADDING;
    let zoom = (f64::from(rect.width()) / width).min(f64::from(rect.height()) / height);
    let to_screen = |x: f64, y: f64| -> Pos2 {
        let dx = (x - (min[0] + max[0]) / 2.0) * zoom;
        let dy = (y - (min[1] + max[1]) / 2.0) * zoom;
        rect.center() + vec2(dx as f32, dy as f32)
    };
    // Line widths and text grow with the model, as for a 600 unit wide drawing.
    let unit = (width / 600.0 * zoom) as f32;

    let painter = ui.painter_at(rect);
    let edge = Stroke::new(0.7 * unit, Color32::from_rgb(0x2b, 0x2b, 0x2b));
    for polygon in &polygons {
        let points = polygon
            .points
            .iter()
            .map(|&[x, y]| to_screen(x, y))
            .collect();
        let [r, g, b] = polygon.color;
        painter.add(Shape::convex_polygon(
            points,
            Color32::from_rgb(r, g, b),
            edge,
        ));
    }

    let ink = Color32::from_rgb(0x11, 0x11, 0x11);
    for arrow in &scene.arrows {
        let color = if arrow.is_dip_direction {
            SLOPE_BLUE
        } else {
            ink
        };
        let [from, to] = [arrow.from, arrow.to].map(|v| {
            let [x, y, _] = camera.project(v);
            to_screen(x, y)
        });
        let width = 2.6 * unit;
        let along = (to - from).normalized();
        let across = vec2(-along.y, along.x);
        let tip = to + along * 1.2 * width;
        let base = tip - along * 6.0 * width;
        painter.line_segment([from, base], Stroke::new(width, color));
        painter.add(Shape::convex_polygon(
            vec![
                tip,
                base + across * 3.0 * width,
                base - across * 3.0 * width,
            ],
            color,
            Stroke::NONE,
        ));
    }

    let font = FontId::proportional(12.0 * unit);
    for label in &scene.labels {
        let [x, y, _] = camera.project(label.at);
        let at = to_screen(x, y);
        // White halo so that labels stay readable over the model.
        for dx in [-1.0, 0.0, 1.0] {
            for dy in [-1.0, 0.0, 1.0] {
                let offset = pos2(at.x + dx * 1.5 * unit, at.y + dy * 1.5 * unit);
                painter.text(
                    offset,
                    Align2::CENTER_BOTTOM,
                    &label.text,
                    font.clone(),
                    Color32::WHITE,
                );
            }
        }
        painter.text(at, Align2::CENTER_BOTTOM, &label.text, font.clone(), ink);
    }
}
