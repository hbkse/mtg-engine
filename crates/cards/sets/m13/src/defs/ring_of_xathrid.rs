use crate::helpers::*;
use crate::ids::RING_OF_XATHRID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Ring of Xathrid: {2}: Regenerate equipped creature. (The next time that creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's black.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    upkeep_ring(
        RING_OF_XATHRID,
        "Ring of Xathrid",
        Color::Black,
        "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's black.",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{2}: Regenerate equipped creature."),
    )
}
