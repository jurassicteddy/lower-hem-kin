//! Kinematic feasibility tests for the five failure modes.

use crate::geometry::{Line, angle_difference, norm360, tan};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Planar,
    Wedge,
    Flexural,
    Direct,
    Oblique,
}

impl Mode {
    pub const ALL: [Mode; 5] = [
        Mode::Planar,
        Mode::Wedge,
        Mode::Flexural,
        Mode::Direct,
        Mode::Oblique,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Mode::Planar => "Planar sliding",
            Mode::Wedge => "Wedge sliding",
            Mode::Flexural => "Flexural toppling",
            Mode::Direct => "Direct toppling",
            Mode::Oblique => "Oblique toppling",
        }
    }

    pub fn is_block_toppling(self) -> bool {
        matches!(self, Mode::Direct | Mode::Oblique)
    }

    pub fn shows_poles(self) -> bool {
        self != Mode::Wedge
    }

    pub fn shows_intersections(self) -> bool {
        self == Mode::Wedge || self.is_block_toppling()
    }
}

/// Slope geometry and strength, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slope {
    pub dip: f64,
    pub dip_direction: f64,
    pub friction: f64,
    pub lateral_limit: f64,
}

impl Default for Slope {
    fn default() -> Self {
        Slope {
            dip: 60.0,
            dip_direction: 180.0,
            friction: 30.0,
            lateral_limit: 20.0,
        }
    }
}

/// Zone of an intersection for direct and oblique toppling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TopplingZone {
    Direct,
    DirectOutsideLimits,
    Oblique,
}

/// Behavior of a base plane for direct and oblique toppling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BasePlane {
    CanSlide,
    NoSliding,
}

impl Slope {
    /// Apparent slope dip along `trend`.
    pub fn apparent_dip(&self, trend: f64) -> f64 {
        (tan(self.dip) * crate::geometry::cos(trend - self.dip_direction))
            .atan()
            .to_degrees()
    }

    fn off_slope(&self, trend: f64) -> f64 {
        angle_difference(trend, self.dip_direction).abs()
    }

    /// Planar sliding test for a pole.
    pub fn is_planar_critical(&self, pole: Line) -> bool {
        let dip = 90.0 - pole.plunge;
        let dip_direction = norm360(pole.trend + 180.0);
        dip > self.friction
            && dip < self.apparent_dip(dip_direction)
            && self.off_slope(dip_direction) <= self.lateral_limit
    }

    /// Wedge sliding test for an intersection.
    pub fn is_wedge_critical(&self, line: Line) -> bool {
        line.plunge > self.friction
            && self.off_slope(line.trend) < 90.0
            && line.plunge < self.apparent_dip(line.trend)
    }

    /// Flexural toppling test for a pole.
    pub fn is_flexural_critical(&self, pole: Line) -> bool {
        pole.plunge < self.dip - self.friction && self.off_slope(pole.trend) <= self.lateral_limit
    }

    /// Direct or oblique toppling zone of an intersection.
    pub fn toppling_zone(&self, line: Line) -> Option<TopplingZone> {
        let off = self.off_slope(line.trend);
        let inside_slope_circle = off >= 90.0 || line.plunge > self.apparent_dip(line.trend);
        if !inside_slope_circle {
            None
        } else if off.min(180.0 - off) <= self.lateral_limit {
            Some(TopplingZone::Direct)
        } else if line.plunge > 90.0 - self.friction {
            Some(TopplingZone::Oblique)
        } else if line.plunge > self.friction {
            Some(TopplingZone::DirectOutsideLimits)
        } else {
            None
        }
    }

    /// Base plane test for a pole.
    pub fn base_plane(&self, pole: Line) -> Option<BasePlane> {
        let dip = 90.0 - pole.plunge;
        let dip_direction = norm360(pole.trend + 180.0);
        let daylights = dip < self.apparent_dip(dip_direction)
            && self.off_slope(dip_direction) <= self.lateral_limit;
        if !daylights {
            None
        } else if dip > self.friction {
            Some(BasePlane::CanSlide)
        } else {
            Some(BasePlane::NoSliding)
        }
    }

    pub fn is_pole_critical(&self, mode: Mode, pole: Line) -> bool {
        match mode {
            Mode::Planar => self.is_planar_critical(pole),
            Mode::Flexural => self.is_flexural_critical(pole),
            Mode::Direct | Mode::Oblique => self.base_plane(pole).is_some(),
            Mode::Wedge => false,
        }
    }

    pub fn is_intersection_critical(&self, mode: Mode, line: Line) -> bool {
        match mode {
            Mode::Wedge => self.is_wedge_critical(line),
            Mode::Oblique => self.toppling_zone(line) == Some(TopplingZone::Oblique),
            Mode::Direct => matches!(
                self.toppling_zone(line),
                Some(TopplingZone::Direct | TopplingZone::DirectOutsideLimits)
            ),
            Mode::Planar | Mode::Flexural => false,
        }
    }
}
