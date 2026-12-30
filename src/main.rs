use lower_hem_kin::KinematicApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("Kinematic Analysis — Stereonet & Block Diagram"),
        ..Default::default()
    };
    eframe::run_native(
        "lower-hem-kin",
        options,
        Box::new(|cc| Ok(Box::new(KinematicApp::new(cc)))),
    )
}

/// Starts the app in the `<canvas id="app">` element of `web/index.html`.
#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .expect("the app needs a browser page");
        let canvas = document
            .get_element_by_id("app")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page needs a canvas with id \"app\"");
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(KinematicApp::new(cc)))),
            )
            .await;
        if let Some(loading) = document.get_element_by_id("loading") {
            match started {
                Ok(()) => loading.remove(),
                Err(error) => {
                    loading.set_text_content(Some(&format!("The app could not start: {error:?}")))
                }
            }
        }
    });
}
