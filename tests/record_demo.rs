//! Records the README demo clip from the real app, without a window.
//! Needs a GPU and `ffmpeg`, so it does not run by default:
//! `cargo test --release --test record_demo -- --ignored`
//! It replaces `kinematic_demo.mp4` and `kinematic_demo.gif`.

use std::io::Write as _;
use std::process::{Child, Command, Stdio};

use eframe::egui::{
    self, Color32, FontId, Id, Key, LayerId, Modifiers, Order, Pos2, Stroke, pos2, vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lower_hem_kin::KinematicApp;

const WIDTH: f32 = 1600.0;
const HEIGHT: f32 = 1000.0;
const FPS: usize = 30;

const MP4: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/kinematic_demo.mp4");
const GIF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/kinematic_demo.gif");

/// The app with the caption and pointer of the demo painted on top.
struct Demo {
    app: KinematicApp,
    caption: &'static str,
    pointer: Pos2,
    is_pressed: bool,
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        let layer = LayerId::new(Order::Debug, Id::unique("demo overlay"));
        let painter = ui.ctx().layer_painter(layer);
        if !self.caption.is_empty() {
            let text = painter.layout_no_wrap(
                self.caption.to_owned(),
                FontId::proportional(22.0),
                Color32::WHITE,
            );
            let center = pos2(WIDTH / 2.0, HEIGHT - 50.0);
            let back = egui::Rect::from_center_size(center, text.size() + vec2(40.0, 22.0));
            painter.rect_filled(back, 10, Color32::from_rgb(0x2b, 0x33, 0x42));
            painter.galley(center - text.size() / 2.0, text, Color32::WHITE);
        }
        let radius = if self.is_pressed { 11.0 } else { 9.0 };
        let fill = Color32::from_rgba_unmultiplied(230, 60, 60, 110);
        let edge = Stroke::new(2.0, Color32::from_rgb(200, 40, 40));
        painter.circle(self.pointer, radius, fill, edge);
    }
}

struct Recorder {
    harness: Harness<'static, Demo>,
    encoder: Child,
    frames: usize,
}

impl Recorder {
    fn new() -> Self {
        let harness = Harness::builder()
            .with_size([WIDTH, HEIGHT])
            .with_theme(egui::Theme::Light)
            .with_step_dt(1.0 / FPS as f32)
            .wgpu()
            .build_eframe(|cc| Demo {
                app: KinematicApp::new(cc),
                caption: "",
                pointer: pos2(WIDTH * 0.4, HEIGHT * 0.6),
                is_pressed: false,
            });
        let size = format!("{WIDTH}x{HEIGHT}");
        let encoder = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"])
            .args(["-s", &size, "-r", &FPS.to_string(), "-i", "-"])
            .args(["-c:v", "libx264", "-preset", "slow", "-crf", "23"])
            .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart", MP4])
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg must be installed");
        Recorder {
            harness,
            encoder,
            frames: 0,
        }
    }

    /// Advances the app by one frame and writes it to the video.
    fn frame(&mut self) {
        self.harness.step();
        let image = self.harness.render().expect("render");
        let pipe = self.encoder.stdin.as_mut().expect("ffmpeg input");
        pipe.write_all(image.as_raw()).expect("write frame");
        self.frames += 1;
    }

    /// Records still frames until the clip is `seconds` long.
    fn hold_until(&mut self, seconds: f32) {
        while self.frames < (seconds * FPS as f32) as usize {
            self.frame();
        }
    }

    fn caption(&mut self, caption: &'static str) {
        self.harness.state_mut().caption = caption;
    }

    /// Moves the pointer smoothly to `target`.
    fn glide(&mut self, target: Pos2, seconds: f32) {
        let start = self.harness.state().pointer;
        let steps = (seconds * FPS as f32) as usize;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let eased = t * t * (3.0 - 2.0 * t);
            let at = start + (target - start) * eased;
            self.harness.state_mut().pointer = at;
            self.harness.hover_at(at);
            self.frame();
        }
    }

    fn press(&mut self) {
        let at = self.harness.state().pointer;
        self.harness.state_mut().is_pressed = true;
        self.harness.drag_at(at);
        self.frame();
    }

    fn release(&mut self) {
        let at = self.harness.state().pointer;
        self.harness.state_mut().is_pressed = false;
        self.harness.drop_at(at);
        self.frame();
    }

    fn click_at(&mut self, target: Pos2) {
        self.glide(target, 0.7);
        self.press();
        self.release();
    }

    fn click(&mut self, label: &str) {
        let target = self.harness.get_by_label(label).rect().center();
        self.click_at(target);
    }

    fn drag(&mut self, path: &[Pos2], seconds_per_leg: f32) {
        self.glide(path[0], 0.6);
        self.press();
        for &point in &path[1..] {
            self.glide(point, seconds_per_leg);
        }
        self.release();
    }

    /// Drags a slider through `values`.
    fn slide(&mut self, label: &str, values: &[f32], seconds_per_leg: f32) {
        let slider = self
            .harness
            .get_all_by_label(label)
            .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Slider)
            .expect("slider");
        let rect = slider.rect();
        let node = slider.accesskit_node();
        let min = node.min_numeric_value().expect("minimum") as f32;
        let max = node.max_numeric_value().expect("maximum") as f32;
        let now = node.numeric_value().expect("value") as f32;
        let rail = rect.x_range().shrink(rect.height() / 2.5);
        let at = |value: f32| {
            let x = egui::lerp(rail, (value - min) / (max - min));
            pos2(x, rect.center().y)
        };
        let path: Vec<Pos2> = std::iter::once(now)
            .chain(values.iter().copied())
            .map(at)
            .collect();
        self.drag(&path, seconds_per_leg);
    }

    /// Drags on the block diagram to turn it, then turns it back.
    fn rotate_block(&mut self, dx: f32, dy: f32, seconds_per_leg: f32) {
        let start = pos2(1280.0, 360.0);
        self.drag(&[start, start + vec2(dx, dy), start], seconds_per_leg);
    }

    fn type_data(&mut self, text: &str) {
        let editor = self
            .harness
            .get_by_role(egui::accesskit::Role::MultilineTextInput)
            .rect();
        // The reported box includes the lines that are scrolled out of view.
        self.click_at(editor.min + vec2(90.0, 40.0));
        self.harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
        self.frame();
        for character in text.chars() {
            if character == '\n' {
                self.harness.key_press(Key::Enter);
            } else {
                self.harness.event(egui::Event::Text(character.to_string()));
            }
            self.frame();
        }
    }

    fn finish(mut self) {
        drop(self.encoder.stdin.take());
        let status = self.encoder.wait().expect("ffmpeg");
        assert!(status.success(), "ffmpeg could not write the MP4");
        let filter = "fps=10,scale=900:-1:flags=lanczos,split[a][b];\
                      [a]palettegen=stats_mode=diff[p];\
                      [b][p]paletteuse=dither=none:diff_mode=rectangle";
        let status = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-i", MP4, "-vf", filter, GIF])
            .status()
            .expect("ffmpeg");
        assert!(status.success(), "ffmpeg could not write the GIF");
    }
}

#[test]
#[ignore = "needs a GPU and ffmpeg; replaces the demo clip"]
fn record_demo_clip() {
    let mut r = Recorder::new();

    r.caption("Kinematic analysis: interactive stereonet + 3D block diagram");
    r.hold_until(1.0);
    r.glide(pos2(700.0, 420.0), 1.0);
    r.hold_until(3.0);

    r.caption("Each input has a built-in definition");
    r.click("What is slope dip?");
    r.hold_until(5.2);
    r.click("What is slope dip?");
    r.hold_until(6.0);

    r.caption("Planar sliding: the stereonet and block diagram update live");
    r.slide("Slope dip ψf (°)", &[76.0, 50.0], 1.8);
    r.hold_until(11.0);

    r.caption("Wedge sliding: drag the block diagram to rotate it in 3D");
    r.click("Wedge sliding");
    r.rotate_block(150.0, 40.0, 1.3);
    r.hold_until(15.0);

    r.caption("Flexural toppling: poles beyond the slip limit plane (ψf − φ)");
    r.click("Flexural toppling");
    r.hold_until(18.0);

    r.caption("Direct toppling: column axes and base-plane poles");
    r.click("Direct toppling");
    r.hold_until(20.0);
    r.caption("Oblique toppling: intersections outside the lateral limits");
    r.click("Oblique toppling");
    r.hold_until(22.0);

    r.caption("Enter your own discontinuity data (dip, dip direction) and update");
    r.click("Planar sliding");
    r.type_data("45 170\n48 182\n52 176\n40 165\n80 355\n75 10\n62 130\n58 232");
    r.click("Update plot");
    r.frame();
    // Fails the recording if the typed data did not reach the plot.
    r.harness.get_by_label("8 planes · 28 intersections");
    r.hold_until(28.0);

    r.caption("Lower-hemisphere kinematic analysis, written in Rust with egui");
    r.glide(pos2(700.0, 450.0), 1.0);
    r.hold_until(30.0);
    assert_eq!(r.frames, 30 * FPS, "the actions overran the 30-second clip");
    r.finish();
}
