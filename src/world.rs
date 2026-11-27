//! Sanal masaüstü dünyası: monitör dikdörtgenlerinin birleşimi, fiziksel piksel koordinatları.
//! Varlıklar bitişik kenardan geçer; bitişik olmayan bölgeye geçemez.

use crate::win::monitors::MonitorInfo;

/// (x, y, w, h)
pub type Rect = (i32, i32, i32, i32);

#[derive(Debug, Clone, Default)]
pub struct World {
    pub rects: Vec<Rect>,
}

fn inside(r: &Rect, x: f32, y: f32) -> bool {
    x >= r.0 as f32 && x < (r.0 + r.2) as f32 && y >= r.1 as f32 && y < (r.1 + r.3) as f32
}

fn clamp_into(r: &Rect, x: f32, y: f32) -> (f32, f32) {
    // Sağ/alt kenar dışlayıcı: 1 px içeri.
    (x.clamp(r.0 as f32, (r.0 + r.2) as f32 - 1.0), y.clamp(r.1 as f32, (r.1 + r.3) as f32 - 1.0))
}

impl World {
    pub fn from_monitors(m: &[MonitorInfo]) -> Self {
        Self { rects: m.iter().map(|m| (m.x, m.y, m.w, m.h)).collect() }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.rects.iter().any(|r| inside(r, x, y))
    }

    /// Noktaya en yakın dünya içi nokta (içerideyse kendisi).
    pub fn nearest_inside(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.contains(x, y) {
            return Some((x, y));
        }
        self.rects
            .iter()
            .map(|r| clamp_into(r, x, y))
            .min_by(|a, b| {
                let da = (a.0 - x).powi(2) + (a.1 - y).powi(2);
                let db = (b.0 - x).powi(2) + (b.1 - y).powi(2);
                da.total_cmp(&db)
            })
    }

    /// Dışarıdaki bir noktadan dünyaya doğru birim normal (içerideyse None).
    pub fn inward_normal(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.contains(x, y) {
            return None;
        }
        let (nx, ny) = self.nearest_inside(x, y)?;
        let (dx, dy) = (nx - x, ny - y);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        Some((dx / l, dy / l))
    }

    /// Tüm dikdörtgenleri kapsayan sınır kutusu.
    pub fn bounds(&self) -> Option<Rect> {
        let mut it = self.rects.iter();
        let f = it.next()?;
        let (mut x0, mut y0, mut x1, mut y1) = (f.0, f.1, f.0 + f.2, f.1 + f.3);
        for r in it {
            x0 = x0.min(r.0);
            y0 = y0.min(r.1);
            x1 = x1.max(r.0 + r.2);
            y1 = y1.max(r.1 + r.3);
        }
        Some((x0, y0, x1 - x0, y1 - y0))
    }
}

/// `--fake-monitors "1920x1080+0+0,1280x1024+1920+100@1.5"` → sahte monitörler.
/// Her öğe `WxH+X+Y` ve isteğe bağlı `@ölçek`. İlk öğe birincil sayılır.
pub fn parse_fake_monitors(s: &str) -> Result<Vec<MonitorInfo>, String> {
    let mut out = Vec::new();
    for (i, item) in s.split(',').map(str::trim).filter(|t| !t.is_empty()).enumerate() {
        let (geom, scale) = match item.split_once('@') {
            Some((g, sc)) => (g, sc.parse::<f32>().map_err(|_| format!("gecersiz olcek: {item}"))?),
            None => (item, 1.0),
        };
        let (size, pos) = geom.split_once('+').ok_or_else(|| format!("gecersiz: {item}"))?;
        let (w, h) = size.split_once('x').ok_or_else(|| format!("gecersiz boyut: {item}"))?;
        let (x, y) = pos.split_once('+').ok_or_else(|| format!("gecersiz konum: {item}"))?;
        let p = |t: &str| t.parse::<i32>().map_err(|_| format!("gecersiz sayi: {item}"));
        out.push(MonitorInfo {
            x: p(x)?,
            y: p(y)?,
            w: p(w)?,
            h: p(h)?,
            dpi: (96.0 * scale) as u32,
            scale,
            primary: i == 0,
        });
    }
    if out.is_empty() {
        return Err("bos monitor listesi".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w2() -> World {
        World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] }
    }

    #[test]
    fn crossing_adjacent_edge_stays_inside() {
        let w = w2();
        assert!(w.contains(1919.5, 500.0) && w.contains(1920.5, 500.0));
        assert!(!w.contains(-1.0, 500.0));
    }

    #[test]
    fn gap_is_outside_and_normal_points_back() {
        let w = World { rects: vec![(0, 0, 1000, 1000), (1200, 0, 1000, 1000)] };
        assert!(!w.contains(1100.0, 500.0));
        let n = w.inward_normal(1100.0, 500.0).unwrap();
        assert!(n.0.abs() > 0.99 && n.1.abs() < 0.01);
        let (x, y) = w.nearest_inside(1100.0, 500.0).unwrap();
        assert!(w.contains(x, y));
    }

    #[test]
    fn vertical_offset_layout_bounds() {
        let w = World { rects: vec![(0, 0, 1920, 1080), (1920, 300, 1280, 1024)] };
        assert_eq!(w.bounds(), Some((0, 0, 3200, 1324)));
        assert!(!w.contains(2000.0, 100.0));
        assert!(w.nearest_inside(2000.0, 100.0).is_some());
    }

    #[test]
    fn fake_monitors_parse() {
        let m = parse_fake_monitors("1920x1080+0+0, 1280x1024+1920+100@1.5").unwrap();
        assert_eq!(m.len(), 2);
        assert!(m[0].primary && !m[1].primary);
        assert_eq!((m[1].x, m[1].y, m[1].w, m[1].h), (1920, 100, 1280, 1024));
        assert!((m[1].scale - 1.5).abs() < 1e-6);
        assert!(parse_fake_monitors("abc").is_err());
    }
}
