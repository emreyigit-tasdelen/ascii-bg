//! Tohum: OS entropisi veya `--seed N`. SplitMix64; varlık başına bölünebilir akışlar.

#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// OS entropisinden tohum.
    pub fn from_os() -> Self {
        let mut b = [0u8; 8];
        getrandom::fill(&mut b).expect("OS entropisi alinamadi");
        Self(u64::from_le_bytes(b))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// [0, 1) aralığında f32.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Bağımsız alt akış (örn. varlık kimliğine göre); ana akışı ilerletmez.
    pub fn split(&self, id: u64) -> Rng {
        let mut r = Rng(self.0 ^ id.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        r.next_u64();
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let (mut a, mut b) = (Rng::new(42), Rng::new(42));
        for _ in 0..8 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn split_streams_differ_and_range_ok() {
        let r = Rng::new(7);
        assert_ne!(r.split(1).next_u64(), r.split(2).next_u64());
        let mut s = r.split(3);
        for _ in 0..100 {
            let x = s.next_f32();
            assert!((0.0..1.0).contains(&x));
        }
    }
}
