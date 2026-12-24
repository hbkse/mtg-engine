use crate::helpers::*;
use crate::ids::RIDGELINE_RAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ridgeline Rager: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDGELINE_RAGER,
        "Ridgeline Rager",
        "{2}{R}",
        &["Beast"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
