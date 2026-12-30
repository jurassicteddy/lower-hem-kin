//! Orientations, vectors (East, North, Up) and the stereographic projections.
//! All angles are in degrees.

pub type Vec3 = [f64; 3];

/// A line, such as a pole or the intersection of two planes.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub trend: f64,
    pub plunge: f64,
}

/// A plane given by dip and dip direction.
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub dip: f64,
    pub dip_direction: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    EqualArea,
    EqualAngle,
}

pub fn sin(degrees: f64) -> f64 {
    degrees.to_radians().sin()
}

pub fn cos(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

pub fn tan(degrees: f64) -> f64 {
    degrees.to_radians().tan()
}

/// Signed angular difference `a - b`, in [-180, 180).
pub fn angle_difference(a: f64, b: f64) -> f64 {
    (((a - b) % 360.0 + 540.0) % 360.0) - 180.0
}

pub fn norm360(angle: f64) -> f64 {
    (angle % 360.0 + 360.0) % 360.0
}

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, factor: f64) -> Vec3 {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 { a } else { scale(a, 1.0 / len) }
}

pub fn vector_of(line: Line) -> Vec3 {
    let horizontal = cos(line.plunge);
    [
        sin(line.trend) * horizontal,
        cos(line.trend) * horizontal,
        -sin(line.plunge),
    ]
}

/// Lower-hemisphere line along `v`.
pub fn line_of(v: Vec3) -> Line {
    let v = if v[2] > 0.0 { scale(v, -1.0) } else { v };
    Line {
        trend: norm360(v[0].atan2(v[1]).to_degrees()),
        plunge: (-v[2] / length(v)).min(1.0).asin().to_degrees(),
    }
}

pub fn pole_of(plane: Plane) -> Line {
    Line {
        trend: norm360(plane.dip_direction + 180.0),
        plunge: 90.0 - plane.dip,
    }
}

/// Points of the great circle of `plane`, one per degree.
pub fn great_circle(plane: Plane) -> Vec<Line> {
    let dd = plane.dip_direction;
    let strike = [sin(dd - 90.0), cos(dd - 90.0), 0.0];
    let down_dip = vector_of(Line {
        trend: dd,
        plunge: plane.dip,
    });
    (0..=180)
        .map(|step| {
            let angle = f64::from(step);
            let mut v = add(scale(strike, cos(angle)), scale(down_dip, sin(angle)));
            v[2] -= 1e-12; // keep horizontal points on their own side
            line_of(v)
        })
        .collect()
}

impl Projection {
    /// Distance from the net center of a line with this plunge, for a net of radius `radius`.
    pub fn radius_of(self, plunge: f64, radius: f64) -> f64 {
        let half = (90.0 - plunge) / 2.0;
        match self {
            Projection::EqualArea => radius * std::f64::consts::SQRT_2 * sin(half),
            Projection::EqualAngle => radius * tan(half),
        }
    }

    /// Inverse of [`Projection::radius_of`].
    pub fn plunge_at(self, distance: f64, radius: f64) -> f64 {
        let half = match self {
            Projection::EqualArea => (distance / (radius * std::f64::consts::SQRT_2))
                .min(1.0)
                .asin(),
            Projection::EqualAngle => (distance / radius).atan(),
        };
        90.0 - 2.0 * half.to_degrees()
    }
}
