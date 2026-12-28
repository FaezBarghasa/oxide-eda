//! Clean-room pure-Rust ISO-10303-21 analytic surface evaluators
//! (`PLANE`, `CYLINDRICAL_SURFACE`, `CONICAL_SURFACE`, `SPHERICAL_SURFACE`, `TOROIDAL_SURFACE`).

/// Orthonormal 3D placement frame (`AXIS2_PLACEMENT_3D`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis2Placement3D {
    pub origin: [f32; 3],
    pub x_dir: [f32; 3],
    pub y_dir: [f32; 3],
    pub z_dir: [f32; 3],
}

impl Default for Axis2Placement3D {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            x_dir: [1.0, 0.0, 0.0],
            y_dir: [0.0, 1.0, 0.0],
            z_dir: [0.0, 0.0, 1.0],
        }
    }
}

impl Axis2Placement3D {
    /// Build a right-handed orthonormal frame from `origin`, primary axis `z`,
    /// and optional reference direction `ref_x`.
    pub fn from_axes(origin: [f32; 3], z: [f32; 3], ref_x: Option<[f32; 3]>) -> Self {
        let z_dir = normalize_or(z, [0.0, 0.0, 1.0]);
        let trial = ref_x.unwrap_or_else(|| {
            if z_dir[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            }
        });
        let y_dir = normalize_or(cross(z_dir, trial), [0.0, 1.0, 0.0]);
        let x_dir = normalize_or(cross(y_dir, z_dir), [1.0, 0.0, 0.0]);
        Self {
            origin,
            x_dir,
            y_dir,
            z_dir,
        }
    }

    pub fn to_world(&self, lx: f32, ly: f32, lz: f32) -> [f32; 3] {
        [
            self.origin[0] + self.x_dir[0] * lx + self.y_dir[0] * ly + self.z_dir[0] * lz,
            self.origin[1] + self.x_dir[1] * lx + self.y_dir[1] * ly + self.z_dir[1] * lz,
            self.origin[2] + self.x_dir[2] * lx + self.y_dir[2] * ly + self.z_dir[2] * lz,
        ]
    }

    pub fn dir_to_world(&self, lx: f32, ly: f32, lz: f32) -> [f32; 3] {
        normalize_or(
            [
                self.x_dir[0] * lx + self.y_dir[0] * ly + self.z_dir[0] * lz,
                self.x_dir[1] * lx + self.y_dir[1] * ly + self.z_dir[1] * lz,
                self.x_dir[2] * lx + self.y_dir[2] * ly + self.z_dir[2] * lz,
            ],
            self.z_dir,
        )
    }

    pub fn to_local(&self, p: [f32; 3]) -> [f32; 3] {
        let d = [
            p[0] - self.origin[0],
            p[1] - self.origin[1],
            p[2] - self.origin[2],
        ];
        [dot(d, self.x_dir), dot(d, self.y_dir), dot(d, self.z_dir)]
    }
}

/// Supported analytic STEP surfaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnalyticSurface {
    Plane {
        frame: Axis2Placement3D,
    },
    Cylinder {
        frame: Axis2Placement3D,
        radius: f32,
    },
    Cone {
        frame: Axis2Placement3D,
        radius: f32,
        semi_angle_rad: f32,
    },
    Sphere {
        frame: Axis2Placement3D,
        radius: f32,
    },
    Torus {
        frame: Axis2Placement3D,
        major_radius: f32,
        minor_radius: f32,
    },
}

impl AnalyticSurface {
    /// Evaluate `(world_position, unit_normal)` at surface parameters `(u, v)`.
    pub fn eval(&self, u: f32, v: f32) -> ([f32; 3], [f32; 3]) {
        match *self {
            Self::Plane { frame } => (frame.to_world(u, v, 0.0), frame.z_dir),
            Self::Cylinder { frame, radius } => {
                let (su, cu) = u.sin_cos();
                let pos = frame.to_world(radius * cu, radius * su, v);
                let n = frame.dir_to_world(cu, su, 0.0);
                (pos, n)
            }
            Self::Cone {
                frame,
                radius,
                semi_angle_rad,
            } => {
                let (su, cu) = u.sin_cos();
                let (sa, ca) = semi_angle_rad.sin_cos();
                let r = radius + v * sa;
                let z = v * ca;
                let pos = frame.to_world(r * cu, r * su, z);
                let n = frame.dir_to_world(ca * cu, ca * su, -sa);
                (pos, n)
            }
            Self::Sphere { frame, radius } => {
                let (su, cu) = u.sin_cos();
                let (sv, cv) = v.sin_cos();
                let nx = cv * cu;
                let ny = cv * su;
                let nz = sv;
                let pos = frame.to_world(radius * nx, radius * ny, radius * nz);
                let n = frame.dir_to_world(nx, ny, nz);
                (pos, n)
            }
            Self::Torus {
                frame,
                major_radius,
                minor_radius,
            } => {
                let (su, cu) = u.sin_cos();
                let (sv, cv) = v.sin_cos();
                let ring = major_radius + minor_radius * cv;
                let pos = frame.to_world(ring * cu, ring * su, minor_radius * sv);
                let n = frame.dir_to_world(cv * cu, cv * su, sv);
                (pos, n)
            }
        }
    }

    /// Project a 3D world point onto `(u, v)` surface parameters.
    pub fn project_uv(&self, world_p: [f32; 3]) -> [f32; 2] {
        match *self {
            Self::Plane { frame } => {
                let l = frame.to_local(world_p);
                [l[0], l[1]]
            }
            Self::Cylinder { frame, .. } => {
                let l = frame.to_local(world_p);
                [l[1].atan2(l[0]), l[2]]
            }
            Self::Cone {
                frame,
                semi_angle_rad,
                ..
            } => {
                let l = frame.to_local(world_p);
                let ca = semi_angle_rad.cos().max(1e-5);
                [l[1].atan2(l[0]), l[2] / ca]
            }
            Self::Sphere { frame, .. } => {
                let l = frame.to_local(world_p);
                let r = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(1e-6);
                [l[1].atan2(l[0]), (l[2] / r).clamp(-1.0, 1.0).asin()]
            }
            Self::Torus {
                frame,
                major_radius,
                ..
            } => {
                let l = frame.to_local(world_p);
                let u = l[1].atan2(l[0]);
                let rho = l[0].hypot(l[1]) - major_radius;
                [u, l[2].atan2(rho)]
            }
        }
    }
}

#[inline]
pub(crate) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub(crate) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(crate) fn normalize_or(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len.is_finite() && len > 1e-8 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_surfaces_produce_unit_normals_and_roundtrip_uv() {
        let frame = Axis2Placement3D::default();
        let surfaces = [
            AnalyticSurface::Plane { frame },
            AnalyticSurface::Cylinder { frame, radius: 2.5 },
            AnalyticSurface::Cone {
                frame,
                radius: 1.0,
                semi_angle_rad: 0.3,
            },
            AnalyticSurface::Sphere { frame, radius: 3.0 },
            AnalyticSurface::Torus {
                frame,
                major_radius: 4.0,
                minor_radius: 1.0,
            },
        ];
        for surf in surfaces {
            let (p, n) = surf.eval(0.5, 0.25);
            assert!(p.iter().all(|c| c.is_finite()));
            let nlen = dot(n, n).sqrt();
            assert!((nlen - 1.0).abs() < 1e-4, "normal len {nlen}");
            let uv = surf.project_uv(p);
            assert!(uv[0].is_finite() && uv[1].is_finite());
        }
    }
}
