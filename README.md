# Kinematic analysis: stereonet and block diagram

Interactive lower-hemisphere stereonet for kinematic analysis of rock-slope
failure, with a rotatable 3D block diagram. Enter the slope and the
discontinuities, then check which can slide or topple.

**[Open the app](https://jurassicteddy.github.io/lower-hem-kin/lower-hem-kin.html)**
runs in your browser, nothing to install.

- Failure modes: planar sliding, wedge sliding, flexural toppling, direct
  toppling and oblique toppling.
- Inputs: slope dip and dip direction, friction angle, lateral limits, and one
  discontinuity per line as `dip dipdirection` (for example `45 175`).
  Intersections are computed for every pair.
- Equal-area or equal-angle projection, with an optional polar grid.
- Shows the slope plane, daylight envelope, slip limit, lateral limits and the
  polar and planar friction cones.

![Demo: stereonet and block diagram for planar, wedge and toppling failure](kinematic_demo.gif)

[MP4 version](kinematic_demo.mp4) (smaller file, sharper picture).

## Use

Open the link above, or open `lower-hem-kin.html` from a download in a web browser.
It is a single file that needs no server and no internet connection. Use
**Load example** to see a worked case.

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
