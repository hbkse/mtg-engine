use crate::helpers::*;
use crate::ids::ABBEY_MATRON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Abbey Matron: {W}, {T}: This creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABBEY_MATRON,
        "Abbey Matron",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![],
            Effect::pump_self(0, 3),
        )
        .with_text("{W}, {T}: This creature gets +0/+3 until end of turn."),
    )
}
