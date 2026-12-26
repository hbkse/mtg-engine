//! The transposition table: what the search settled about each state, in a
//! fixed amount of memory.
//!
//! A search can meet millions of states; the table never holds more than
//! its budget (`Options::table_bytes`). It is sharded (one lock each), and
//! each shard is a hash map whose bucket array is allowed to grow only up
//! to the largest size that fits the shard's share of the budget, plus the
//! winning edges' words (a quarter of the budget, counted per shard). A
//! shard that is full when a new state is put in it *evicts*: it keeps the
//! entries that cost most to search again and drops the rest.
//!
//! # Why evicting keeps the search sound
//!
//! An entry is only a memo: what the search found below that state (a win,
//! or with `complete`, that every line from it was searched and none
//! wins). The search's answer for a state never depends on an entry being
//! there: a state with no entry is searched again, and since the engine is
//! deterministic and the key is all of the state that anything looks at
//! (`position`), the search below it finds the same wins and the same
//! completeness. So an evicted
//! entry costs time, never correctness: a proof (`complete` at the start)
//! still means every line was searched, and a win is still a line played
//! by the replay rule. The search still ends: without any table, the depth
//! first search with the cycle check on the current line unfolds a finite
//! graph into a finite tree.
//!
//! What eviction can lose is the report's *detail*: the winning graph
//! (`Entry::edges`) the report reads every winning line and the cards in
//! wins from. So the policy drops, in order: entries that aren't wins,
//! least work first (the nodes searched below them: a leaf or a near-leaf
//! is cheap to search again, a state near the start is not), then wins,
//! least work first; and never the start's entry. A search that evicted a
//! win says so (`Report::evicted_wins`): its winning lines and the cards in
//! wins are then those still in the table (`signatures_truncated`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::canon::Key;

/// A winning edge: the step from a state to a child that wins, in words.
#[derive(Clone, Debug)]
pub struct Edge {
    /// The steps in words (passes and mana abilities left out).
    pub words: Vec<String>,
    /// The cards the steps' actions name.
    pub cards: Vec<String>,
    pub child: Key,
}

impl Edge {
    /// The heap bytes this edge holds, about.
    fn bytes(&self) -> usize {
        let strings = |v: &Vec<String>| {
            v.capacity() * std::mem::size_of::<String>()
                + v.iter().map(|s| s.capacity()).sum::<usize>()
        };
        std::mem::size_of::<Edge>() + strings(&self.words) + strings(&self.cards)
    }
}

/// Of the states reached from one in a main phase within that phase, itself
/// too, with nothing to resolve: whether one of them isn't as good as the
/// same state in a step after that phase, so that waiting for that step
/// might do something else (`search::Worker::visit`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unlike {
    /// The beginning of combat after this phase.
    pub combat: bool,
    /// The end step after this phase, the turn's last.
    pub end: bool,
}

impl Unlike {
    pub fn with(self, other: Unlike) -> Unlike {
        Unlike {
            combat: self.combat || other.combat,
            end: self.end || other.end,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub win: bool,
    /// Whether `win` is final: every line from here was searched (no
    /// budget cut, no cycle cut, no unexplored branch below).
    pub complete: bool,
    /// Terminal win.
    pub won_here: bool,
    /// Lines from here were cut where they went back to a state on the line
    /// it was searched on: a win, but not all of its lines are here, so
    /// it's searched again if met on another.
    pub looped: bool,
    /// The steps the search can't skip above it (`Unlike`).
    pub unlike: Unlike,
    /// How many states were expanded searching below this one (saturating):
    /// what evicting it would cost to search again.
    pub work: u32,
    pub edges: Vec<Edge>,
}

impl Entry {
    /// A state that's won.
    pub fn won_here() -> Entry {
        Entry {
            win: true,
            complete: true,
            won_here: true,
            ..Entry::default()
        }
    }

    fn edge_bytes(&self) -> usize {
        self.edges.capacity() * std::mem::size_of::<Edge>()
            + self.edges.iter().map(Edge::bytes).sum::<usize>()
    }
}

/// The smallest bucket array a shard is given (so a tiny budget still
/// works).
const MIN_BUCKETS: usize = 1 << 10;

/// The bytes one bucket of a shard's map takes: the key and entry, and
/// the map's control byte.
const BUCKET_BYTES: usize = std::mem::size_of::<(Key, Entry)>() + 1;

struct Shard {
    map: HashMap<Key, Entry>,
    /// Heap bytes the entries' edges hold.
    edge_bytes: usize,
}

/// The shared transposition table, bounded.
pub struct Table {
    shards: Vec<Mutex<Shard>>,
    /// The most entries a shard's map may hold: the capacity of the largest
    /// bucket array that fits the shard's budget.
    max_entries: usize,
    /// The most edge bytes a shard may hold.
    max_edge_bytes: usize,
    /// Never evicted.
    root: Key,
    evicted: AtomicU64,
    evicted_wins: AtomicU64,
}

/// How many entries a map with `buckets` buckets holds before it grows
/// (std's hash map: seven eighths of a power of two).
fn capacity_of(buckets: usize) -> usize {
    buckets / 8 * 7
}

impl Table {
    /// A table of about `bytes` at most (three quarters for the maps'
    /// bucket arrays, a quarter for the winning edges), never evicting
    /// `root`.
    pub fn new(bytes: usize, root: Key) -> Table {
        let map_bytes = bytes / 4 * 3;
        // Shards of a power of two buckets each (what the map grows to),
        // as many as fill the budget: between 64 and 127 of them, or fewer
        // for a budget too small for 64 of the smallest.
        let per_shard = (map_bytes / 64 / BUCKET_BYTES).max(MIN_BUCKETS);
        let buckets = 1usize << (usize::BITS - 1 - per_shard.leading_zeros());
        let n = (map_bytes / (buckets * BUCKET_BYTES)).clamp(1, 127);
        Table {
            shards: (0..n)
                .map(|_| {
                    Mutex::new(Shard {
                        map: HashMap::new(),
                        edge_bytes: 0,
                    })
                })
                .collect(),
            max_entries: capacity_of(buckets),
            max_edge_bytes: (bytes / 4 / n).max(1 << 16),
            root,
            evicted: AtomicU64::new(0),
            evicted_wins: AtomicU64::new(0),
        }
    }

    fn shard(&self, k: Key) -> &Mutex<Shard> {
        &self.shards[(k % self.shards.len() as u128) as usize]
    }

    /// Whether `k` wins, whether that's final and what's `Unlike` below it,
    /// if settled.
    pub fn get(&self, k: Key) -> Option<(bool, bool, Unlike)> {
        self.shard(k)
            .lock()
            .expect("table")
            .map
            .get(&k)
            .filter(|e| !e.looped)
            .map(|e| (e.win, e.complete, e.unlike))
    }

    /// Records what was found about `k` (the first entry written stays:
    /// every worker that searches a state finds the same), but for one
    /// `looped`.
    pub fn put(&self, k: Key, e: Entry) {
        let mut shard = self.shard(k).lock().expect("table");
        match shard.map.get(&k) {
            Some(old) if old.looped && !e.looped => {
                let bytes = old.edge_bytes();
                shard.edge_bytes -= bytes;
                shard.map.remove(&k);
            }
            Some(_) => return,
            None => {}
        }
        // Full: the map would grow past its budget with one more entry.
        if shard.map.len() >= self.max_entries {
            self.evict(&mut shard, None);
        }
        let bytes = e.edge_bytes();
        if shard.edge_bytes + bytes > self.max_edge_bytes {
            self.evict(&mut shard, Some(self.max_edge_bytes / 2));
        }
        shard.edge_bytes += bytes;
        shard.map.insert(k, e);
    }

    /// Evicts from a full shard: the entries least worth keeping (not
    /// wins before wins, least work first; never the start), down to
    /// three eighths of the most entries (so the map refills without
    /// growing), or with `edges_to`, until the edges take no more than
    /// that. The map is rebuilt at its full size, so it never grows.
    fn evict(&self, shard: &mut Shard, edges_to: Option<usize>) {
        let mut order: Vec<(bool, u32, Key)> = shard
            .map
            .iter()
            .filter(|(k, _)| **k != self.root)
            .map(|(k, e)| (e.win, e.work, *k))
            .collect();
        order.sort_unstable();
        let mut drop: Vec<Key> = vec![];
        match edges_to {
            None => {
                let keep = self.max_entries / 8 * 3;
                let n = shard.map.len().saturating_sub(keep).min(order.len());
                drop.extend(order[..n].iter().map(|(_, _, k)| *k));
            }
            Some(to) => {
                let mut bytes = shard.edge_bytes;
                for (win, _, k) in &order {
                    if bytes <= to {
                        break;
                    }
                    if *win && let Some(e) = shard.map.get(k) {
                        let b = e.edge_bytes();
                        if b > 0 {
                            bytes -= b;
                            drop.push(*k);
                        }
                    }
                }
            }
        }
        let mut wins = 0;
        for k in &drop {
            if let Some(e) = shard.map.remove(k) {
                shard.edge_bytes -= e.edge_bytes();
                wins += u64::from(e.win);
            }
        }
        self.evicted.fetch_add(drop.len() as u64, Ordering::Relaxed);
        self.evicted_wins.fetch_add(wins, Ordering::Relaxed);
        // Rebuilt at full size: no deleted slots left behind, so the map
        // refills to `max_entries` without growing past its budget.
        let mut map = HashMap::with_capacity(self.max_entries);
        map.extend(shard.map.drain());
        shard.map = map;
    }

    /// How many entries have been evicted, and how many of them wins.
    pub fn evictions(&self) -> (u64, u64) {
        (
            self.evicted.load(Ordering::Relaxed),
            self.evicted_wins.load(Ordering::Relaxed),
        )
    }

    /// The table once the search is over, read without locks.
    pub fn freeze(self) -> Frozen {
        Frozen {
            shards: self
                .shards
                .into_iter()
                .map(|m| m.into_inner().expect("table").map)
                .collect(),
        }
    }

    /// The most bytes the table can take (its maps at full size, and the
    /// edges), for reports.
    pub fn budget(&self) -> usize {
        let buckets = (self.max_entries / 7) * 8;
        self.shards.len() * (buckets * BUCKET_BYTES + self.max_edge_bytes)
    }
}

/// The table after the search, for the report.
pub struct Frozen {
    shards: Vec<HashMap<Key, Entry>>,
}

impl Frozen {
    pub fn get(&self, k: Key) -> Option<&Entry> {
        self.shards[(k % self.shards.len() as u128) as usize].get(&k)
    }
    pub fn len(&self) -> usize {
        self.shards.iter().map(|m| m.len()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The bytes the maps' bucket arrays and the edges take.
    pub fn bytes(&self) -> usize {
        self.shards
            .iter()
            .map(|m| {
                let buckets = (m.capacity() / 7) * 8;
                buckets * BUCKET_BYTES + m.values().map(Entry::edge_bytes).sum::<usize>()
            })
            .sum()
    }
    pub fn entries(&self) -> impl Iterator<Item = (&Key, &Entry)> {
        self.shards.iter().flat_map(|m| m.iter())
    }
}
