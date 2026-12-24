use crate::helpers::*;
use crate::ids::CAPASHEN_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Capashen Knight: First strike (This creature deals combat damage before creatures without first strike.)
// {1}{W}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPASHEN_KNIGHT,
        "Capashen Knight",
        "{1}{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{W}: This creature gets +1/+0 until end of turn."),
    )
}
