use crate::helpers::*;
use crate::ids::CAPASHEN_TEMPLAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Capashen Templar: {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPASHEN_TEMPLAR,
        "Capashen Templar",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
