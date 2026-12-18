use crate::core::configuration::CameraMeta;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Convert Blender coordinates (x, y, z-up) to Three.js coordinates (x, y-up, z).
    pub fn from_blender(a: [f64; 3]) -> Self {
        Self {
            x: a[0],
            y: a[2],
            z: -a[1],
        }
    }

    pub fn sub(self, o: Self) -> Self {
        Self {
            x: self.x - o.x,
            y: self.y - o.y,
            z: self.z - o.z,
        }
    }

    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self {
            x: self.y * o.z - self.z * o.y,
            y: self.z * o.x - self.x * o.z,
            z: self.x * o.y - self.y * o.x,
        }
    }

    pub fn len(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 1e-12 {
            Self {
                x: self.x / l,
                y: self.y / l,
                z: self.z / l,
            }
        } else {
            self
        }
    }
}

/// Normalized rectangle (0.0..=1.0) inside the square 1:1 room stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl NormRect {
    pub fn to_css_style(self) -> String {
        format!(
            "left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%;",
            self.left * 100.0,
            self.top * 100.0,
            self.width * 100.0,
            self.height * 100.0
        )
    }
}

const HERO_INNER_SCALE: f64 = 941.0 / 1672.0;
const HERO_INNER_OFFSET: f64 = (1.0 - HERO_INNER_SCALE) * 0.5;

/// Project a 3D Blender point onto normalized UV (0..1, top-left origin) of the widescreen `hero.jpg` (1672×941).
pub fn project_point(cam: &CameraMeta, blender_pt: [f64; 3]) -> Option<(f64, f64)> {
    let pos = Vec3::from_blender(cam.pos);
    let fwd = Vec3::from_blender(cam.fwd).normalize();
    let up_hint = Vec3::from_blender(cam.up).normalize();
    let right = fwd.cross(up_hint).normalize();
    let up = right.cross(fwd).normalize();

    let p = Vec3::from_blender(blender_pt).sub(pos);
    let z = p.dot(fwd);
    if z <= 0.05 {
        return None;
    }
    let tan_half_fov = (cam.fov.to_radians() * 0.5).tan();
    let ndc_x = p.dot(right) / (z * tan_half_fov);
    let ndc_y = p.dot(up) / (z * tan_half_fov);

    let u_sq = ndc_x * 0.5 + 0.5;
    let u = u_sq * HERO_INNER_SCALE + HERO_INNER_OFFSET;
    let v = 0.5 - ndc_y * 0.5;
    Some((u, v))
}

/// Project a Blender axis-aligned bounding box `[min, max]` into a clamped screen-space `NormRect`.
pub fn project_box(cam: &CameraMeta, min: [f64; 3], max: [f64; 3]) -> Option<NormRect> {
    let xs = [min[0], max[0]];
    let ys = [min[1], max[1]];
    let zs = [min[2], max[2]];

    let mut min_u = f64::INFINITY;
    let mut max_u = f64::NEG_INFINITY;
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    let mut any = false;

    for &x in &xs {
        for &y in &ys {
            for &z in &zs {
                if let Some((u, v)) = project_point(cam, [x, y, z]) {
                    min_u = min_u.min(u);
                    max_u = max_u.max(u);
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                    any = true;
                }
            }
        }
    }

    if !any {
        return None;
    }
    let l = min_u.clamp(0.0, 1.0);
    let t = min_v.clamp(0.0, 1.0);
    let r = max_u.clamp(0.0, 1.0);
    let b = max_v.clamp(0.0, 1.0);
    if r <= l || b <= t {
        return None;
    }
    Some(NormRect {
        left: l,
        top: t,
        width: r - l,
        height: b - t,
    })
}

/// Project the CRT monitor glass rectangle using its exact Blender center, width, and height.
pub fn project_screen(cam: &CameraMeta, center: [f64; 3], w: f64, h: f64) -> Option<NormRect> {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let min = [center[0] - hw, center[1], center[2] - hh];
    let max = [center[0] + hw, center[1], center[2] + hh];
    project_box(cam, min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_projection_is_centered_in_unit_square() {
        let cam = CameraMeta {
            pos: [0.2, -1.7, 1.4],
            fwd: [-0.0375, 0.9841, -0.1734],
            up: [-0.0066, 0.1733, 0.9849],
            fov: 72.0,
        };
        let rect = project_screen(&cam, [-0.02, 0.321, 1.035], 0.36, 0.27);
        assert!(rect.is_some());
        if let Some(r) = rect {
            assert!(r.left > 0.40 && r.left < 0.48, "left={}", r.left);
            assert!(r.top > 0.4 && r.top < 0.55, "top={}", r.top);
            assert!(r.width > 0.05 && r.width < 0.12, "width={}", r.width);
            assert!(r.height > 0.08 && r.height < 0.2, "height={}", r.height);
        }
    }
}
