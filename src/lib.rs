//! # mtg-engine
//!
//! A rules engine for Magic: The Gathering built from the Comprehensive
//! Rules. This crate is the facade over the crates that make it up, so
//! that a card edit recompiles only the cards it touches:
//!
//! - `mtg_engine_core` (`crates/core`): the rules, the game state, the card
//!   vocabulary, `Scenario` and the card registry; everything here but
//!   [`cards`] is re-exported from it, and its documentation is the
//!   engine's;
//! - `mtg_engine_cards` (`crates/cards`): the card store, one crate per
//!   home set (`crates/cards/sets/<code>`, one file per card) combined by
//!   this aggregator, the token definitions and the tables generated from
//!   the card data (`cards::ids`, `cards::token_ids`, the sets'
//!   manifests). Having it in the program puts its cards in the registry
//!   (it supplies them at link time), so nothing needs setting up.
//!
//! A position to play from (`crates/testing/tests/engine/scenario.rs` runs this):
//!
//! ```text
//! use mtg_engine::cards::ids::*;
//! use mtg_engine::*;
//!
//! let p0 = PlayerId(0);
//! let s = Scenario::new()
//!     .battlefield(p0, &[FOREST, FOREST])
//!     .hand(p0, &[BEAR_CUB])
//!     .build();
//! assert_eq!(s.turn.step, Step::PrecombatMain);
//! assert_eq!(s.priority, Some(p0));
//! ```

pub use mtg_engine_core::*;

/// The implemented cards: the card registry's lookups
/// (`mtg_engine_core::registry`: compiled and runtime-registered cards)
/// and the compiled cards' tables (`mtg_engine_cards`).
pub mod cards {
    pub use mtg_engine_cards::{
        SetEntry, SetManifest, Status, built_cards, card_printed, compiled_cards, constants,
        display_json, export, home_set, ids, language, language_pack, languages, manifest,
        manifests, names, printings_of, set_list, sets, token_ids, token_printings, tokens,
    };
    pub use mtg_engine_core::registry::*;
}
