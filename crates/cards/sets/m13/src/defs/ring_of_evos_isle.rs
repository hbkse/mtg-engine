use crate::helpers::*;
use crate::ids::RING_OF_EVOS_ISLE;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Ring of Evos Isle: {2}: Equipped creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
// At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's blue.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    upkeep_ring(
        RING_OF_EVOS_ISLE,
        "Ring of Evos Isle",
        Color::Blue,
        "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's blue.",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Hexproof),
        )
        .with_text("{2}: Equipped creature gains hexproof until end of turn."),
    )
}
