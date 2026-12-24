use crate::helpers::*;
use crate::ids::HONOR_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Honor Guard: {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONOR_GUARD,
        "Honor Guard",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
