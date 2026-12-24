//! A tiny deterministic PRNG (SplitMix64) so that a `GameState` is fully
//! reproducible from its seed and action history. No external dependency, and
//! the generator state serializes with the rest of the game.
//!
//! Rule 701.24a: to shuffle is to randomize the order so that no player knows
//! it (`Rng::shuffle`, a Fisher-Yates shuffle seeded by the game).

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Rng {
    state: u64,
    /// Set only on a copy of the game that looks at each way something could
    /// turn out (`engine::suppose`).
    #[serde(skip)]
    script: Option<Script>,
}

/// What the random picks come out as, instead of being random: the first
/// ones as `forced` says, the rest 0; and how many outcomes each had.
#[derive(Clone, Debug)]
struct Script {
    forced: Arc<Vec<u64>>,
    /// How many have been picked by this copy.
    at: usize,
    /// Of every pick made with this script, by any copy (one thrown away as
    /// a question comes up included), the number of outcomes it had.
    outcomes: Arc<Mutex<Vec<u64>>>,
}

impl PartialEq for Script {
    fn eq(&self, other: &Script) -> bool {
        self.forced == other.forced && self.at == other.at
    }
}

impl Eq for Script {}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng {
            state: seed,
            script: None,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform-ish integer in `0..n` (returns 0 when `n == 0`), to pick one
    /// of a list by.
    pub fn below(&mut self, n: u64) -> u64 {
        crate::lookups::note_pick();
        self.number(n)
    }

    /// `below`, when the number itself is what's random (a coin, a die).
    pub fn number(&mut self, n: u64) -> u64 {
        if let Some(script) = &mut self.script
            && n > 0
        {
            let at = script.at;
            script.at += 1;
            let mut outcomes = script.outcomes.lock().expect("no one panics with it");
            if outcomes.len() == at {
                outcomes.push(n);
            }
            return script.forced.get(at).map_or(0, |pick| pick % n);
        }
        if n == 0 { 0 } else { self.next_u64() % n }
    }

    /// Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        crate::lookups::note_pick();
        self.shuffle_ordered(items);
    }

    /// `shuffle`, of what has an order in the game already (a library, rule
    /// 401.2), not just the one it was listed in.
    pub fn shuffle_ordered<T>(&mut self, items: &mut [T]) {
        // An order isn't one of a few outcomes to look at: always at random.
        let script = self.script.take();
        for i in (1..items.len()).rev() {
            let j = self.number(i as u64 + 1) as usize;
            items.swap(i, j);
        }
        self.script = script;
    }

    /// From now on, picks come out as `forced` says and then 0.
    pub(crate) fn follow(&mut self, forced: Vec<u64>) {
        self.script = Some(Script {
            forced: Arc::new(forced),
            at: 0,
            outcomes: Arc::default(),
        });
    }

    /// How many outcomes each pick since `follow` had.
    pub(crate) fn outcomes(&self) -> Vec<u64> {
        self.script.as_ref().map_or(vec![], |script| {
            script
                .outcomes
                .lock()
                .expect("no one panics with it")
                .clone()
        })
    }
}
