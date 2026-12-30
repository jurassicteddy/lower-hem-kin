//! Help and criteria text. `**text**` marks emphasis.

pub const SLOPE_DIP: &str = "The angle of the slope face (pit wall or bench face) measured downward from horizontal, from 0° (flat) to 90° (vertical). It sets the **slope plane** great circle on the stereonet, and with the dip direction it sets the **daylight envelope**. Steeper slopes expose more discontinuities, so more of them can daylight.";
pub const SLOPE_DIP_DIRECTION: &str = "The compass bearing, measured clockwise from north (0–359°), of the direction the slope face points downhill. For example, 180° is a face looking south. Failures move roughly in this direction, and the **lateral limits** are centred on it.";
pub const FRICTION: &str = "The shear strength of a discontinuity surface expressed as an angle, assuming friction only and no cohesion. A block on a plane slides only if the plane, or the intersection line, dips more steeply than φ. It sets the **polar** and **planar friction cones** and the **slip limit** (slope dip − φ). Typical values are 25–40°, depending on rock type, roughness and infill.";
pub const LATERAL_LIMITS: &str = "An angular tolerance (±) either side of the slope dip direction. Planes whose dip direction falls outside it strike too obliquely to the face to start sliding or toppling, because side rock restrains the block. Values of ±20° to ±30° are commonly used. It is drawn as two dashed lines on the stereonet.";

pub const DATA_FORMAT: &str = "One plane per line: **dip dipdirection** (e.g. **45 175**). Intersections are computed for every pair.";
pub const DISCLAIMER: &str = "Based on the Maptek PointModeller kinematic analysis concepts (slope plane, daylight envelope, slip limit, lateral limits, polar and planar friction cones). The direct/oblique toppling zone boundaries follow the usual stereonet convention and are an interpretation. Use them for screening only, not as a substitute for a stability analysis.";

pub const PLANAR: &[&str] = &[
    "**Planar sliding:** a block or layer dislodges and slides down a single failure plane. Poles are plotted.",
    "A pole is **critical** when it is **outside the polar friction cone** (plane dip > φ), **inside the daylight envelope** (plane dip < apparent slope dip in its dip direction, so it daylights in the face) and **between the lateral limits** (dip direction within ±LL of the slope dip direction).",
];
pub const WEDGE: &[&str] = &[
    "**Wedge sliding:** a block slides along the line where two discontinuities intersect. Intersections are plotted.",
    "An intersection is **critical** when it is **inside the planar friction cone** (plunge > φ) and **outside, or shallower than, the slope plane** (plunge < apparent slope dip along its trend, so the line daylights in the face).",
];
pub const FLEXURAL: &[&str] = &[
    "**Flexural toppling:** steep layers dipping into the slope flex forward and slip on one another. Poles are plotted.",
    "Slip limit plane: dip = ψf − φ, dip direction = αf. A pole is **critical** when it is **outside, or steeper than, the slip limit plane** (pole plunge < ψf − φ) and **between the lateral limits** (pole trend within ±LL of αf, so the plane dips into the slope).",
];
pub const DIRECT: &[&str] = &[
    "**Direct toppling:** steep blocks break and rotate forward over a basal plane. Intersections give the column axes and poles give the base planes.",
    "**Intersections:** must lie inside the slope great circle. **Zone 1** (direct) is within the lateral limits. **Zone 2** (direct) is outside the lateral limits with plunge between φ and 90 − φ. **Zone 3** (oblique) is outside the lateral limits and near-vertical (plunge > 90 − φ).",
    "**Base planes:** must daylight and lie within the lateral limits. A pole **outside the polar friction cone** (zone 1) can also slide, so sliding and toppling may combine. A pole **inside it** (zones 2 & 3) will not slide but can still release blocks.",
];
/// Shown before the direct toppling text in oblique mode.
pub const OBLIQUE_INTRO: &str = "**Oblique toppling:** as intersections approach vertical and lie outside the lateral limits, blocks are more likely to topple sideways. Critical intersections are those in **zone 3**.";
