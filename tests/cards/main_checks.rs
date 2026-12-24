//! The card suite's checks over every card in the store: `card_data` (each
//! definition against its Scryfall data), `smoke_all_cards` and
//! `queries_agreement` (every card played through `apply` and the client
//! queries; narrowed with `CARDS_SET`, split with `CARDS_PART`), `printings`
//! (reprints) and `localization` (the language packs, the cards' words
//! included). The card suite's other binaries, `cards_<from>_<to>`
//! (`main_<from>_<to>.rs`), hold each card's own tests; all of them link the
//! card store. The harness they share is `mtg_engine_testing`
//! (`crates/testing/src/`); `scripts/card_test_groups.py` lists the
//! binaries.
//!
//! Run some of them with filters (a file is `<file>::`, a test its name):
//! `cargo test --test cards_checks -- <file>:: <name> ...`.

/// The shared harness (`crates/testing/src/lib.rs`), and what only the
/// card suite needs.
mod common {
    use mtg_engine::*;
    pub use mtg_engine_testing::*;

    /// A definition as JSON, read on a thread with room for it: writing a
    /// deeply nested effect takes well over 100 KB of stack a level when the
    /// engine is optimized, more in all than a test's thread has.
    pub fn definition_json(def: &CardDefinition) -> serde_json::Value {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(32 << 20)
                .spawn_scoped(scope, || serde_json::to_value(def).unwrap())
                .unwrap()
                .join()
                .unwrap()
        })
    }

    /// The cards the every-card sweeps (`smoke_all_cards`, `queries_agreement`)
    /// check, with their names: every implemented card, or, when the
    /// `CARDS_SET` environment variable names set codes (`CARDS_SET=snc` or
    /// `CARDS_SET=snc,neo`), only the implemented cards those sets print. One
    /// set takes seconds this way; the full sweep has no `CARDS_SET`.
    /// `CARDS_PART=k/n` (0 <= k < n) keeps every `n`th of those from the `k`th: the parts `0/n` to `n-1/n` together are
    /// the whole sweep, each card in one, so a sweep too long for one run is
    /// run in parts. `CARDS_SINCE=<commit>` keeps only the cards whose own file
    /// changed since then: enough for new cards when nothing else changed.
    /// Test selection only: nothing in the engine reads them.
    pub fn sweep_cards() -> Vec<(OracleId, String)> {
        let mut cards = cards::implemented();
        if let Some(codes) = std::env::var("CARDS_SET")
            .ok()
            .filter(|v| !v.trim().is_empty())
        {
            let mut wanted = std::collections::HashSet::new();
            for code in codes.split(',').map(|c| c.trim().to_lowercase()) {
                let set = cards::manifest(&code)
                    .unwrap_or_else(|| panic!("CARDS_SET: the data has no set `{code}`"));
                wanted.extend(set.entries.iter().map(|e| e.card.clone()));
            }
            cards.retain(|(id, _)| wanted.contains(id));
        }
        if let Some(commit) = std::env::var("CARDS_SINCE")
            .ok()
            .filter(|v| !v.trim().is_empty())
        {
            let changed = changed_since(commit.trim());
            cards.retain(|(id, _)| changed.contains(id.as_str()));
        }
        if let Some(part) = std::env::var("CARDS_PART")
            .ok()
            .filter(|v| !v.trim().is_empty())
        {
            let (k, n) = part
                .split_once('/')
                .and_then(|(k, n)| {
                    Some((
                        k.trim().parse::<usize>().ok()?,
                        n.trim().parse::<usize>().ok()?,
                    ))
                })
                .filter(|(k, n)| k < n)
                .unwrap_or_else(|| panic!("CARDS_PART: `{part}` isn't k/n with 0 <= k < n"));
            cards = cards.into_iter().skip(k).step_by(n).collect();
        }
        cards
    }

    /// The oracle ids of the cards whose file differs from `commit`'s, or is
    /// new, committed or not.
    fn changed_since(commit: &str) -> std::collections::HashSet<String> {
        let root = env!("CARGO_MANIFEST_DIR");
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .current_dir(root)
                .args(args)
                .args(["--", "crates/cards/sets"])
                .output()
                .expect("git runs");
            assert!(out.status.success(), "CARDS_SINCE: git {args:?} failed");
            String::from_utf8(out.stdout).expect("paths are UTF-8")
        };
        let files = git(&["diff", "--name-only", "--diff-filter=d", commit])
            + &git(&["ls-files", "--others", "--exclude-standard"]);
        let ids: std::collections::HashSet<String> = files
            .lines()
            .filter_map(|file| file.strip_suffix(".rs")?.split_once("/src/defs/"))
            .map(|(shard, stem)| {
                // The generated list has a `("<oracle id>", defs::<file>::card),` line each.
                let list = std::fs::read_to_string(format!("{root}/{shard}/src/lib.rs"))
                    .expect("the shard's list");
                let entry = list
                    .lines()
                    .find(|l| {
                        ["", "r#"]
                            .iter()
                            .any(|raw| l.ends_with(&format!("defs::{raw}{stem}::card),")))
                    })
                    .unwrap_or_else(|| panic!("CARDS_SINCE: {stem} isn't in {shard}'s list"));
                entry.split('"').nth(1).expect("an oracle id").to_string()
            })
            .collect();
        assert!(
            !ids.is_empty(),
            "CARDS_SINCE: no card changed since {commit}"
        );
        ids
    }
}

use mtg_engine_testing::queries_common;

mod card_data;
mod localization;
mod printings;
mod queries_agreement;
mod smoke_all_cards;
