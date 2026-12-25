//! Cards the vocabulary can't express exactly yet, each with the primitive
//! it needs (see [`Blocked`]), by oracle id: a card listed here is blocked
//! in every set that prints it, and isn't in the registry.
//!
//! An entry is `Blocked { card: CARD, needs: "<primitive> (rule NNN)" }`,
//! naming the missing primitive the same way for every card that needs it
//! (a card needing several is listed once per primitive); `build.rs` reads
//! this list for the set manifests, so keep that shape. `rules_coverage`
//! ignores this file: naming a rule here doesn't count as citing it.

use crate::Blocked;
#[allow(unused_imports)]
use crate::ids::*;

/// Every blocked card, by name.
pub const BLOCKED: &[Blocked] = &[
    Blocked {
        card: BLACKER_LOTUS,
        needs: "a physical action: tearing the card into pieces",
    },
    Blocked {
        card: CHAOS_ORB,
        needs: "a physical dexterity action: flipping the card onto the table (rule 100.1)",
    },
    Blocked {
        card: FALLING_STAR,
        needs: "a physical dexterity action: flipping the card onto the table (rule 100.1)",
    },
    Blocked {
        card: HELA_MISTRESS_OF_DARKNESS_DARK_TUTOR,
        needs: "the rules for Vengeance spells, not in the Comprehensive Rules yet: whether one that's countered is exiled too (rule 205.3k)",
    },
];
