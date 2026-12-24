use crate::helpers::*;
use crate::ids::ANGELFIRE_CRUSADER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Angelfire Crusader: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELFIRE_CRUSADER,
        "Angelfire Crusader",
        "{3}{W}",
        &["Human", "Soldier", "Knight"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
