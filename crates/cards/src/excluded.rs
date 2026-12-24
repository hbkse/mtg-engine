//! Cards deliberately left unsupported, each with its reason (see
//! [`Excluded`] and [`Exclusion`]), by oracle id: a card listed here is
//! excluded in every set that prints it, and isn't in the registry. Unlike
//! a blocked card, it waits on no engine piece: it needs a part of the
//! game this engine doesn't play.
//!
//! An entry is `Excluded { card: CARD, reason: Exclusion::Reason }`;
//! `build.rs` reads this list for the set manifests, so keep that shape.

use crate::ids::*;
use crate::{Excluded, Exclusion};

/// Every excluded card, by name.
pub const EXCLUDED: &[Excluded] = &[
    // "Remove this card from your deck before playing if you're not
    // playing for ante." Its ability has a player ante a card.
    Excluded {
        card: AMULET_OF_QUOZ,
        reason: Exclusion::Ante,
    },
    // "Remove this card from your deck before playing if you're not
    // playing for ante." Its ability exchanges ownership of cards.
    Excluded {
        card: BRONZE_TABLET,
        reason: Exclusion::Ante,
    },
    // "Discard your hand, ante the top card of your library, then draw
    // seven cards."
    Excluded {
        card: CONTRACT_FROM_BELOW,
        reason: Exclusion::Ante,
    },
    // "You own target card in the ante. Exchange that card with the top
    // card of your library."
    Excluded {
        card: DARKPACT,
        reason: Exclusion::Ante,
    },
    // "Each player antes the top card of their library."
    Excluded {
        card: DEMONIC_ATTORNEY,
        reason: Exclusion::Ante,
    },
    // "{T}, Ante Jeweled Bird: Put all other cards you own from the ante into
    // your graveyard, then draw a card."
    Excluded {
        card: JEWELED_BIRD,
        reason: Exclusion::Ante,
    },
    // "Each player may ante the top card of their library. If a player
    // does, that player's life total becomes 20."
    Excluded {
        card: REBIRTH,
        reason: Exclusion::Ante,
    },
    // "Players play a Magic subgame, using their libraries as their decks.
    // Each player who doesn't win the subgame loses half their life, rounded
    // up."
    Excluded {
        card: SHAHRAZAD,
        reason: Exclusion::Subgame,
    },
    // "Remove this card from your deck before playing if you're not
    // playing for ante." Its ability exchanges ownership permanently.
    Excluded {
        card: TEMPEST_EFREET,
        reason: Exclusion::Ante,
    },
    // "Remove this card from your deck before playing if you're not
    // playing for ante." Its ability has a player ante a card.
    Excluded {
        card: TIMMERIAN_FIENDS,
        reason: Exclusion::Ante,
    },
];
