//! `--bench N`: N kare çizim süresi (ort/p99), süreç CPU ve RAM özeti.

use std::time::Instant;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

pub struct Bench {
    samples: Vec<f32>,
    n: usize,
    t0: Instant,
}

fn ft(f: FILETIME) -> f64 {
    ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 10_000.0 // 100 ns → ms
}

/// Süreç CPU süresi (ms) ve çalışma kümesi (MB).
fn proc_stats() -> (f64, f64) {
    let (mut c, mut e, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    let mut m = PROCESS_MEMORY_COUNTERS { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: yerel yapılar; geçerli sahte tutamaç.
    unsafe {
        let h = GetCurrentProcess();
        let _ = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u);
        let _ = GetProcessMemoryInfo(h, &mut m, m.cb);
    }
    (ft(k) + ft(u), m.WorkingSetSize as f64 / 1_048_576.0)
}

pub fn percentile(sorted: &[f32], p: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[(((sorted.len() - 1) as f32) * p).round() as usize]
}

impl Bench {
    pub fn new(n: usize) -> Self {
        Self { samples: Vec::with_capacity(n), n, t0: Instant::now() }
    }

    /// Örnek ekler; N dolunca `true`.
    pub fn push(&mut self, ms: f32) -> bool {
        if self.samples.is_empty() {
            self.t0 = Instant::now();
        }
        self.samples.push(ms);
        self.samples.len() >= self.n
    }

    pub fn report(&mut self, cpu_start_ms: f64) -> String {
        let wall = self.t0.elapsed().as_secs_f64() * 1000.0;
        let (cpu, ram) = proc_stats();
        self.samples.sort_by(|a, b| a.total_cmp(b));
        let avg = self.samples.iter().sum::<f32>() / self.samples.len().max(1) as f32;
        format!(
            "bench: {} kare | ort {:.2} ms | p99 {:.2} ms | CPU {:.1}% (1 çekirdek) | RAM {:.0} MB | fps {:.1}",
            self.samples.len(),
            avg,
            percentile(&self.samples, 0.99),
            (cpu - cpu_start_ms) / wall * 100.0,
            ram,
            self.samples.len() as f64 / (wall / 1000.0)
        )
    }

    pub fn cpu_now() -> f64 {
        proc_stats().0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_basic() {
        let v: Vec<f32> = (1..=100).map(|x| x as f32).collect();
        assert_eq!(percentile(&v, 0.99), 99.0);
        assert_eq!(percentile(&v, 0.0), 1.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }
}
