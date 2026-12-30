//! Renders the window without a display, for a visual check.
//! Needs a GPU, so it does not run by default:
//! `SCREENSHOT_DIR=shots cargo test --test screenshot -- --ignored`

use egui_kittest::Harness;
use lower_hem_kin::KinematicApp;
use lower_hem_kin::kinematics::Mode;

#[test]
#[ignore = "needs a GPU"]
fn render_every_mode() {
    let dir = std::env::var("SCREENSHOT_DIR").expect("set SCREENSHOT_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    for (width, height) in [(1400.0, 1000.0), (800.0, 1600.0)] {
        let mut harness = Harness::builder()
            .with_size([width, height])
            .with_theme(eframe::egui::Theme::Light) // the harness default is dark
            .wgpu()
            .build_eframe(|cc| KinematicApp::new(cc));
        for mode in Mode::ALL {
            harness.state_mut().settings.mode = mode;
            harness.run();
            let image = harness.render().unwrap();
            image.save(format!("{dir}/{width}-{mode:?}.png")).unwrap();
        }
    }
}
