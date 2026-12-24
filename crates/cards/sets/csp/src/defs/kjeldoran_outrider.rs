use crate::helpers::*;
use crate::ids::KJELDORAN_OUTRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kjeldoran Outrider: {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_OUTRIDER,
        "Kjeldoran Outrider",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
