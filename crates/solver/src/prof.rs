//! Cheap timers for where the search spends its time (`solve --profile`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub const NAMES: [&str; 17] = [
    "moves: lands",
    "moves: casts",
    "moves: activations",
    "moves: floats",
    "moves: specials",
    "moves: decisions",
    "apply (search)",
    "settle (blocking)",
    "canonical key",
    "payments",
    "floats: abilities()",
    "floats: purity",
    "floats: commute",
    "sources",
    "payments: probes",
    "casts: playable",
    "apply (all)",
];
static NANOS: [AtomicU64; 17] = [const { AtomicU64::new(0) }; 17];
static COUNTS: [AtomicU64; 17] = [const { AtomicU64::new(0) }; 17];

pub struct Timer(usize, Instant);

pub fn time(i: usize) -> Timer {
    Timer(i, Instant::now())
}

impl Drop for Timer {
    fn drop(&mut self) {
        NANOS[self.0].fetch_add(self.1.elapsed().as_nanos() as u64, Ordering::Relaxed);
        COUNTS[self.0].fetch_add(1, Ordering::Relaxed);
    }
}

/// Each timer's total seconds and count, since the last call.
pub fn take() -> Vec<(&'static str, f64, u64)> {
    (0..NAMES.len())
        .map(|i| {
            (
                NAMES[i],
                NANOS[i].swap(0, Ordering::Relaxed) as f64 / 1e9,
                COUNTS[i].swap(0, Ordering::Relaxed),
            )
        })
        .collect()
}
