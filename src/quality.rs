//! Uyarlanır kalite kademeleri (histerezisli). Saf mantık: kare süresi → kademe.
//! 0 tam, 1 bloom kapalı, 2 + frame blend kapalı, 3 + kare hızı yarıya.

pub const MAX_TIER: u8 = 3;
const WINDOW: u32 = 60; // karar penceresi (kare)
const DOWN_WINDOWS: u32 = 2; // ardışık "yavaş" pencere → düşür
const UP_WINDOWS: u32 = 10; // ardışık "rahat" pencere → yükselt
const OVER: f32 = 1.15; // bütçenin üstü = yavaş
const UNDER: f32 = 0.6; // bütçenin altı = rahat

#[derive(Default)]
pub struct Quality {
    pub tier: u8,
    sum: f32,
    n: u32,
    slow: u32,
    calm: u32,
}

impl Quality {
    pub const fn new() -> Self {
        Self { tier: 0, sum: 0.0, n: 0, slow: 0, calm: 0 }
    }

    /// Bir karenin süresini işler; kademe değiştiyse `true`.
    pub fn observe(&mut self, frame_ms: f32, budget_ms: f32) -> bool {
        self.sum += frame_ms;
        self.n += 1;
        if self.n < WINDOW {
            return false;
        }
        let avg = self.sum / self.n as f32;
        self.sum = 0.0;
        self.n = 0;
        if avg > budget_ms * OVER {
            self.slow += 1;
            self.calm = 0;
        } else if avg < budget_ms * UNDER {
            self.calm += 1;
            self.slow = 0;
        } else {
            self.slow = 0; // arada kalan pencere sayaçları sıfırlar (histerezis)
            self.calm = 0;
        }
        if self.slow >= DOWN_WINDOWS && self.tier < MAX_TIER {
            self.tier += 1;
            self.slow = 0;
            return true;
        }
        if self.calm >= UP_WINDOWS && self.tier > 0 {
            self.tier -= 1;
            self.calm = 0;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(q: &mut Quality, ms: f32, windows: u32) -> u32 {
        let mut changes = 0;
        for _ in 0..windows * WINDOW {
            if q.observe(ms, 20.0) {
                changes += 1;
            }
        }
        changes
    }

    #[test]
    fn drops_after_two_slow_windows() {
        let mut q = Quality::default();
        assert_eq!(feed(&mut q, 30.0, 1), 0);
        assert_eq!(feed(&mut q, 30.0, 1), 1);
        assert_eq!(q.tier, 1);
    }

    #[test]
    fn recovers_only_after_long_calm() {
        let mut q = Quality { tier: 2, ..Default::default() };
        assert_eq!(feed(&mut q, 5.0, UP_WINDOWS - 1), 0);
        assert_eq!(feed(&mut q, 5.0, 1), 1);
        assert_eq!(q.tier, 1);
    }

    #[test]
    fn middle_zone_resets_streaks() {
        let mut q = Quality::default();
        feed(&mut q, 30.0, 1);
        feed(&mut q, 15.0, 1); // 12..23 ms arası: tepki yok, sayaç sıfırlanır
        assert_eq!(feed(&mut q, 30.0, 1), 0);
        assert_eq!(q.tier, 0);
    }

    #[test]
    fn tier_is_clamped() {
        let mut q = Quality::default();
        feed(&mut q, 60.0, 20);
        assert_eq!(q.tier, MAX_TIER);
    }
}
