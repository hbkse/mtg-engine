use crate::helpers::*;
use crate::ids::IGNEOUS_CUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Igneous Cur: {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNEOUS_CUR,
        "Igneous Cur",
        "{1}{R}",
        &["Elemental", "Dog"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
