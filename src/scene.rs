//! The block diagram: a small 3D scene for each failure mode and its projection
//! to 2D. Axes are x across the slope, y out of the face and z up.

use crate::geometry::{Vec3, add, cos, cross, dot, scale, sin, sub, tan, unit};
use crate::kinematics::{Mode, Slope};

pub type Rgb = [u8; 3];

const ROCK: Rgb = [196, 178, 150];
const GROUND: Rgb = [170, 170, 160];
const SLIDE: Rgb = [214, 92, 74];
const BLOCK: Rgb = [232, 160, 60];
const SCAR: Rgb = [150, 60, 50];
const LAYER: Rgb = [180, 162, 135];

/// Height of the slope and half width of the model.
const H: f64 = 100.0;
const W: f64 = 100.0;

pub struct Solid {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
    pub color: Rgb,
    /// Color of one face that differs from the rest.
    pub face_color: Option<(usize, Rgb)>,
    /// Draw order group. Higher layers are drawn later.
    pub layer: u8,
    /// An open surface seen from inside, such as a failure scar.
    pub is_open: bool,
}

pub struct Arrow {
    pub from: Vec3,
    pub to: Vec3,
    pub is_dip_direction: bool,
}

pub struct Label {
    pub at: Vec3,
    pub text: String,
}

#[derive(Default)]
pub struct Scene {
    pub solids: Vec<Solid>,
    pub arrows: Vec<Arrow>,
    pub labels: Vec<Label>,
}

impl Scene {
    fn arrow(&mut self, from: Vec3, to: Vec3) {
        self.arrows.push(Arrow {
            from,
            to,
            is_dip_direction: false,
        });
    }

    fn label(&mut self, at: Vec3, text: impl Into<String>) {
        self.labels.push(Label {
            at,
            text: text.into(),
        });
    }
}

/// Extrudes the (y, z) cross section from `x0` to `x1`.
fn prism(section: &[[f64; 2]], x0: f64, x1: f64, color: Rgb) -> Solid {
    let n = section.len();
    let vertices = [x0, x1]
        .iter()
        .flat_map(|&x| section.iter().map(move |&[y, z]| [x, y, z]))
        .collect();
    let mut faces = vec![(0..n).rev().collect(), (n..2 * n).collect::<Vec<_>>()];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![i, j, n + j, n + i]);
    }
    Solid {
        vertices,
        faces,
        color,
        face_color: None,
        layer: 0,
        is_open: false,
    }
}

impl Solid {
    fn transform(mut self, f: impl Fn(Vec3) -> Vec3) -> Self {
        self.vertices = self.vertices.into_iter().map(f).collect();
        self
    }
}

/// Rotation about an axis parallel to x through (y, z).
fn rotate_about_x(v: Vec3, y: f64, z: f64, angle: f64) -> Vec3 {
    let (c, s) = (cos(angle), sin(angle));
    let (dy, dz) = (v[1] - y, v[2] - z);
    [v[0], y + dy * c + dz * s, z - dy * s + dz * c]
}

/// Rotation about an axis parallel to y through (x, z).
fn rotate_about_y(v: Vec3, x: f64, z: f64, angle: f64) -> Vec3 {
    let (c, s) = (cos(angle), sin(angle));
    let (dx, dz) = (v[0] - x, v[2] - z);
    [x + dx * c + dz * s, v[1], z - dx * s + dz * c]
}

struct Builder {
    slope: Slope,
    /// y coordinate of the toe of the face.
    toe: f64,
    scene: Scene,
}

impl Builder {
    fn surface_height(&self, y: f64) -> f64 {
        if y <= 0.0 {
            H
        } else if y >= self.toe {
            0.0
        } else {
            H - y * tan(self.slope.dip)
        }
    }

    fn slope_section(&self, back: f64) -> [[f64; 2]; 4] {
        [[-back, 0.0], [self.toe, 0.0], [0.0, H], [-back, H]]
    }

    fn floor(&mut self, back: f64) {
        let front = self.toe + 90.0;
        let section = [[-back, -14.0], [front, -14.0], [front, 0.0], [-back, 0.0]];
        self.scene.solids.push(prism(&section, -W, W, GROUND));
    }

    fn slope_face_label(&mut self, lift: f64) {
        let text = format!("Slope face {}°", self.slope.dip);
        self.scene.label([W, self.toe / 2.0, H / 2.0 + lift], text);
    }

    /// Dip of the sliding plane or line, and where it reaches the slope crest level.
    fn sliding_geometry(&self) -> (f64, f64) {
        let psi = ((self.slope.friction + self.slope.dip) / 2.0)
            .min(self.slope.dip - 4.0)
            .max(5.0);
        (psi, self.toe - H / tan(psi))
    }

    fn planar(&mut self) {
        let (psi, top) = self.sliding_geometry();
        let back = (-top + 40.0).max(140.0);
        let w = 60.0;
        let toe = self.toe;
        self.floor(back);
        self.scene.solids.extend([
            prism(&self.slope_section(back), -W, -w, ROCK),
            prism(&self.slope_section(back), w, W, ROCK),
        ]);
        let mut base = prism(
            &[[-back, 0.0], [toe, 0.0], [top, H], [-back, H]],
            -w,
            w,
            ROCK,
        );
        base.face_color = Some((3, SLIDE));
        self.scene.solids.push(base);

        let down = [0.0, cos(psi), -sin(psi)];
        let shift = scale(down, 16.0);
        let block = prism(&[[top, H], [toe, 0.0], [0.0, H]], -w, w, BLOCK);
        self.scene.solids.push(block.transform(|v| add(v, shift)));

        let center = [0.0, (top + toe) / 2.0 + shift[1], H * 0.55 + shift[2]];
        self.scene.arrow(center, add(center, scale(down, 55.0)));
        self.scene.label(
            [w + 4.0, (top + toe) / 2.0, H / 2.0],
            format!("Sliding plane {}°", psi.round()),
        );
        self.slope_face_label(6.0);
    }

    fn wedge(&mut self) {
        let (psi, rear) = self.sliding_geometry();
        let back = (-rear + 40.0).max(140.0);
        let a = 60.0;
        self.floor(back);
        self.scene
            .solids
            .push(prism(&self.slope_section(back), -W, W, ROCK));

        let toe_point = [0.0, self.toe, 0.0];
        let rear_point = [0.0, rear, H];
        let (left, right) = ([-a, 0.0, H], [a, 0.0, H]);
        let wedge_vertices = vec![toe_point, rear_point, left, right];
        self.scene.solids.push(Solid {
            vertices: wedge_vertices.clone(),
            faces: vec![vec![0, 1, 2], vec![0, 1, 3]],
            color: SCAR,
            face_color: None,
            layer: 1,
            is_open: true,
        });

        let direction = unit(sub(toe_point, rear_point));
        let shift = scale(direction, 18.0);
        let block = Solid {
            vertices: wedge_vertices,
            faces: vec![vec![0, 1, 2], vec![0, 1, 3], vec![0, 2, 3], vec![1, 2, 3]],
            color: BLOCK,
            face_color: None,
            layer: 2,
            is_open: false,
        };
        self.scene.solids.push(block.transform(|v| add(v, shift)));

        let sum = add(add(toe_point, rear_point), add(left, right));
        let center = add(scale(sum, 0.25), shift);
        self.scene
            .arrow(center, add(center, scale(direction, 60.0)));
        self.scene.label(
            scale(add(toe_point, rear_point), 0.5),
            format!("Line of intersection {}°", psi.round()),
        );
        self.slope_face_label(6.0);
    }

    fn flexural(&mut self) {
        let delta = (90.0 - (self.slope.dip - self.slope.friction) + 10.0).clamp(55.0, 88.0);
        let cot = 1.0 / tan(delta);
        let thickness = 13.0;
        let start = (-H * cot - 5.0).min(-60.0);
        let back = 140.0;
        self.floor(back);
        let rear = [[-back, 0.0], [start, 0.0], [start + H * cot, H], [-back, H]];
        self.scene.solids.push(prism(&rear, -W, W, ROCK));

        // (y at the base, height) of each layer
        let mut slabs = Vec::new();
        let mut y = start;
        while y < self.toe + 4.0 {
            let mut height = H;
            for _ in 0..3 {
                height = self.surface_height(y + thickness / 2.0 + height * cot);
            }
            if height < 6.0 {
                break;
            }
            slabs.push((y, height));
            y += thickness;
        }
        let count = slabs.len();
        for (i, (y, height)) in slabs.into_iter().enumerate() {
            let from_front = count - 1 - i;
            let tilt = if from_front < 4 {
                (4 - from_front) as f64 * 4.5
            } else {
                0.0
            };
            let pivot = y + thickness - 1.2;
            let section = [
                [y, 0.0],
                [pivot, 0.0],
                [pivot + height * cot, height],
                [y + height * cot, height],
            ];
            let color = if i % 2 == 1 { LAYER } else { ROCK };
            let slab = prism(&section, -W, W, color);
            self.scene
                .solids
                .push(slab.transform(|v| rotate_about_x(v, pivot, 0.0, tilt)));
            if tilt > 0.0 {
                let crest = [0.0, y + thickness / 2.0 + height * cot, height];
                let top = rotate_about_x(crest, y + thickness, 0.0, tilt);
                self.scene
                    .arrow(add(top, [0.0, 0.0, 6.0]), add(top, [0.0, 26.0, -4.0]));
            }
        }
        self.scene.label(
            [W, start + H * cot / 2.0, H + 8.0],
            format!("Layers dip {}° into slope", delta.round()),
        );
        self.slope_face_label(10.0);
    }

    /// Direct and oblique toppling.
    fn columns(&mut self, is_oblique: bool) {
        let beta = (self.slope.friction * 0.4).clamp(3.0, 15.0);
        let rise = tan(beta);
        let (start, front, back, width) = (-30.0, self.toe + 8.0, 140.0, 22.0);
        let base_height = |y: f64| ((front - y) * rise).max(0.0);
        self.floor(back);
        let rear = [[-back, 0.0], [start, 0.0], [start, H], [-back, H]];
        self.scene.solids.push(prism(&rear, -W, W, ROCK));
        let section = [[start, 0.0], [front, 0.0], [start, base_height(start)]];
        let mut base = prism(&section, -W, W, ROCK);
        base.face_color = Some((3, SLIDE));
        self.scene.solids.push(base);

        let mut rows = Vec::new();
        let mut y = start;
        while y + width * 0.6 < self.toe + 6.0 {
            rows.push(y);
            y += width;
        }
        let columns = if is_oblique {
            [(-W, -36.0), (-33.0, 31.0), (34.0, W)]
        } else {
            [(-W, -35.0), (-32.0, 32.0), (35.0, W)]
        };
        for (i, &y0) in rows.iter().enumerate() {
            let y1 = y0 + width - 1.5;
            let top = (base_height(y0) + 22.0).max(self.surface_height(y0 + width / 2.0));
            let fraction = if rows.len() > 1 {
                i as f64 / (rows.len() - 1) as f64
            } else {
                1.0
            };
            let tilt = 4.0 + 16.0 * fraction * fraction;
            for (k, &(x0, x1)) in columns.iter().enumerate() {
                let section = [
                    [y0, base_height(y0)],
                    [y1, base_height(y1)],
                    [y1, top],
                    [y0, top],
                ];
                let color = if (i + k) % 2 == 1 { LAYER } else { BLOCK };
                let column = prism(&section, x0 + 1.0, x1 - 1.0, color);
                let pivot_z = base_height(y1);
                self.scene.solids.push(column.transform(|v| {
                    if is_oblique {
                        let sideways = rotate_about_y(v, x1 - 1.0, pivot_z, tilt * 0.9);
                        rotate_about_x(sideways, y1, pivot_z, tilt * 0.35)
                    } else {
                        rotate_about_x(v, y1, pivot_z, tilt)
                    }
                }));
            }
            if i == rows.len() - 1 {
                let from = [0.0, y1, top + 4.0];
                let step = if is_oblique {
                    [40.0, 12.0, -6.0]
                } else {
                    [0.0, 36.0, -8.0]
                };
                self.scene.arrow(from, add(from, step));
            }
        }
        let middle = (start + front) / 2.0;
        self.scene.label(
            [W, middle, base_height(middle) - 6.0],
            format!("Base plane {}°", beta.round()),
        );
        let caption = if is_oblique {
            "Columns topple sideways"
        } else {
            "Columns topple forward"
        };
        self.scene.label([W, start, H + 6.0], caption);
    }
}

pub fn build_scene(slope: Slope, mode: Mode) -> Scene {
    let mut builder = Builder {
        slope,
        toe: H / tan(slope.dip),
        scene: Scene::default(),
    };
    match mode {
        Mode::Planar => builder.planar(),
        Mode::Wedge => builder.wedge(),
        Mode::Flexural => builder.flexural(),
        Mode::Direct => builder.columns(false),
        Mode::Oblique => builder.columns(true),
    }
    let toe = builder.toe;
    let mut scene = builder.scene;
    scene.arrows.push(Arrow {
        from: [0.0, toe + 30.0, 0.5],
        to: [0.0, toe + 80.0, 0.5],
        is_dip_direction: true,
    });
    scene.label(
        [0.0, toe + 84.0, 0.0],
        format!("Slope dip direction {}°", slope.dip_direction),
    );
    scene
}

/// Viewing direction of the block diagram.
#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f64,
    pub elevation: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            yaw: -38.0,
            elevation: 24.0,
        }
    }
}

impl Camera {
    /// Screen x, screen y (down) and depth toward the viewer.
    pub fn project(&self, v: Vec3) -> Vec3 {
        let (cy, sy) = (cos(self.yaw), sin(self.yaw));
        let (ce, se) = (cos(self.elevation), sin(self.elevation));
        let x = v[0] * cy - v[1] * sy;
        let y = v[0] * sy + v[1] * cy;
        [-x, -(v[2] * ce - y * se), y * ce + v[2] * se]
    }

    fn facing(&self, normal: Vec3) -> f64 {
        let ny = normal[0] * sin(self.yaw) + normal[1] * cos(self.yaw);
        ny * cos(self.elevation) + normal[2] * sin(self.elevation)
    }
}

/// A shaded face in screen coordinates.
pub struct Polygon {
    pub points: Vec<[f64; 2]>,
    pub color: Rgb,
    layer: u8,
    depth: f64,
    face_depth: f64,
}

fn centroid(points: &[Vec3]) -> Vec3 {
    let sum = points.iter().fold([0.0; 3], |a, &b| add(a, b));
    scale(sum, 1.0 / points.len() as f64)
}

/// Visible faces, ordered back to front.
pub fn visible_polygons(scene: &Scene, camera: Camera) -> Vec<Polygon> {
    let light = unit([-0.5, 0.7, 0.85]);
    let mut polygons = Vec::new();
    for solid in &scene.solids {
        let center = centroid(&solid.vertices);
        let depth = camera.project(center)[2];
        for (index, face) in solid.faces.iter().enumerate() {
            let corners: Vec<Vec3> = face.iter().map(|&i| solid.vertices[i]).collect();
            let mut normal = unit(cross(
                sub(corners[1], corners[0]),
                sub(corners[2], corners[0]),
            ));
            let face_center = centroid(&corners);
            if dot(normal, sub(face_center, center)) < 0.0 {
                normal = scale(normal, -1.0);
            }
            if !solid.is_open && camera.facing(normal) <= 1e-6 {
                continue;
            }
            if solid.is_open && camera.facing(normal) > 0.0 {
                normal = scale(normal, -1.0);
            }
            let ambient = if solid.is_open { 0.15 } else { 0.0 };
            let shade = 0.5 + 0.5 * dot(normal, light).max(0.0) + ambient;
            let base = match solid.face_color {
                Some((i, color)) if i == index => color,
                _ => solid.color,
            };
            polygons.push(Polygon {
                points: corners
                    .iter()
                    .map(|&v| {
                        let [x, y, _] = camera.project(v);
                        [x, y]
                    })
                    .collect(),
                color: base.map(|c| (f64::from(c) * shade).round().min(255.0) as u8),
                layer: solid.layer,
                depth,
                face_depth: camera.project(face_center)[2],
            });
        }
    }
    polygons.sort_by(|a, b| {
        a.layer
            .cmp(&b.layer)
            .then(a.depth.total_cmp(&b.depth))
            .then(a.face_depth.total_cmp(&b.face_depth))
    });
    polygons
}
