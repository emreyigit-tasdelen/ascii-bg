//! Saf pencere uzlaştırma mantığı (monitör dikdörtgenleri).

pub type Rect = (i32, i32, i32, i32);

#[derive(Debug, PartialEq)]
pub struct Plan {
    /// Korunan: (eski indeks, yeni indeks).
    pub keep: Vec<(usize, usize)>,
    pub create: Vec<usize>,
    pub destroy: Vec<usize>,
}

/// Saf uzlaştırma: aynı dikdörtgen korunur, yeni olan oluşturulur, giden yok edilir.
pub fn reconcile(old: &[Rect], new: &[Rect]) -> Plan {
    let mut keep = Vec::new();
    let mut used = vec![false; old.len()];
    let mut create = Vec::new();
    for (ni, r) in new.iter().enumerate() {
        match old.iter().enumerate().find(|(oi, o)| !used[*oi] && *o == r) {
            Some((oi, _)) => {
                used[oi] = true;
                keep.push((oi, ni));
            }
            None => create.push(ni),
        }
    }
    let destroy = (0..old.len()).filter(|i| !used[*i]).collect();
    Plan { keep, create, destroy }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconcile_keep_create_destroy() {
        let a = (0, 0, 1920, 1080);
        let b = (1920, 0, 1920, 1080);
        let c = (3840, 0, 1280, 1024);
        assert_eq!(
            reconcile(&[a, b], &[a, b]),
            Plan { keep: vec![(0, 0), (1, 1)], create: vec![], destroy: vec![] }
        );
        assert_eq!(reconcile(&[a, b], &[a]), Plan { keep: vec![(0, 0)], create: vec![], destroy: vec![1] });
        assert_eq!(reconcile(&[a], &[a, c]), Plan { keep: vec![(0, 0)], create: vec![1], destroy: vec![] });
        assert_eq!(reconcile(&[b], &[a]), Plan { keep: vec![], create: vec![0], destroy: vec![0] });
    }
}
