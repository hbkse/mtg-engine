use crate::helpers::*;
use crate::ids::FLOWSTONE_CRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Crusher: {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_CRUSHER,
        "Flowstone Crusher",
        "{3}{R}{R}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
}
