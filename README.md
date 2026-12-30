# Kinematic analysis: stereonet and block diagram

Interactive lower-hemisphere stereonet for kinematic analysis of rock-slope
failure, with a rotatable 3D block diagram. Enter the slope and the
discontinuities, then check which can slide or topple.

## ▶️ [RUN THE APP](https://jurassicteddy.github.io/lower-hem-kin/app/)

> **[Click here to run the app](https://jurassicteddy.github.io/lower-hem-kin/app/)**
> in your browser. There is nothing to install.
>
> This is the Rust version (approximately 8 MB). The
> [HTML version](https://jurassicteddy.github.io/lower-hem-kin/lower-hem-kin.html) is much smaller and starts faster.

- Failure modes: planar sliding, wedge sliding, flexural toppling, direct
  toppling and oblique toppling.
- Inputs: slope dip and dip direction, friction angle, lateral limits, and one
  discontinuity per line as `dip dipdirection` (for example `45 175`).
  Intersections are computed for every pair.
- Equal-area or equal-angle projection, with an optional polar grid.
- Shows the slope plane, daylight envelope, slip limit, lateral limits and the
  polar and planar friction cones.

![Demo of the Rust version: stereonet and block diagram for planar, wedge and toppling failure](kinematic_demo.gif)

[MP4 version](kinematic_demo.mp4) (smaller file, sharper picture). The clip shows
the [Rust version](#rust-version).

## Use

[Run the app](https://jurassicteddy.github.io/lower-hem-kin/app/). To work offline, open `lower-hem-kin.html` from a
download in a web browser. It is a single file that needs no server and no internet connection. Use
**Load example** to see a worked case.

## Rust version

The same app is also a Rust package, built with
[egui / eframe](https://github.com/emilk/egui). It runs as a desktop program or
in a browser (WebAssembly). Each push to `main` tests it and publishes it
([workflow](.github/workflows/pages.yml)).

You need Rust 1.95 or later ([rustup](https://rustup.rs)).

```sh
cargo run --release     # desktop program
cargo test              # compares the results with the HTML version
```

Web version:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131
scripts/build-web.sh
python3 -m http.server -d dist 8000     # then open http://localhost:8000
```

If your shell reports `cargo: command not found`, or cargo cannot run `rustc`,
add the Rust tools to your `PATH`. With rustup from Homebrew:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

| Path | Content |
|---|---|
| `src/geometry.rs`, `src/kinematics.rs` | Projections and the kinematic tests |
| `src/data.rs` | Input parser and example data |
| `src/scene.rs` | 3D model for the block diagram |
| `src/stereonet.rs`, `src/view.rs`, `src/app.rs` | Drawing and user interface |
| `tests/parity.rs` | Comparison with `lower-hem-kin.html` |

To record the demo clip again (needs a GPU and `ffmpeg`):
`cargo test --release --test record_demo -- --ignored`.

After a change to the calculations in the HTML file, run
`node tests/reference/make_reference.mjs` to update the reference values.

## Limitations

- Not affiliated with or endorsed by Maptek. It follows the kinematic-analysis
  concepts of the Maptek PointModeller documentation. The boundaries of the direct and oblique toppling zones follow
  the usual stereonet convention and may differ from other software.
- It checks kinematic feasibility only. It does not calculate a factor of safety.
- Educational tool; not a substitute for a geotechnical engineer's judgement.
- Not yet reviewed by a second person.

## Contributors

- [@jurassicteddy](https://github.com/jurassicteddy): author and maintainer
- [Claude](https://github.com/claude) (Anthropic's AI model): co-wrote the code
  and documentation

## License

[MIT](LICENSE).
