//! CPU gürültü: shaders/noise.wgsl ile aynı hash/değer gürültüsü.

fn fract(x: f32) -> f32 {
    x - x.floor()
}

pub fn hash21(px: f32, py: f32) -> f32 {
    let mut qx = fract(px * 123.34);
    let mut qy = fract(py * 456.21);
    let d = qx * (qx + 45.32) + qy * (qy + 45.32);
    qx += d;
    qy += d;
    fract(qx * qy)
}

pub fn vnoise(px: f32, py: f32) -> f32 {
    let (ix, iy) = (px.floor(), py.floor());
    let (fx, fy) = (px - ix, py - iy);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = hash21(ix, iy);
    let b = hash21(ix + 1.0, iy);
    let c = hash21(ix, iy + 1.0);
    let d = hash21(ix + 1.0, iy + 1.0);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        for i in 0..200 {
            let x = i as f32 * 0.37;
            let v = vnoise(x, x * 0.5 + 3.0);
            assert!((0.0..=1.0).contains(&v));
            assert_eq!(v, vnoise(x, x * 0.5 + 3.0));
        }
    }
}
