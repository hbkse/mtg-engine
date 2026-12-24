use crate::helpers::*;
use crate::ids::PERILOUS_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Perilous Shadow: {1}{B}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERILOUS_SHADOW,
        "Perilous Shadow",
        "{2}{B}{B}",
        &["Insect", "Shade"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(2, 2))
            .with_text("{1}{B}: This creature gets +2/+2 until end of turn."),
    )
}
