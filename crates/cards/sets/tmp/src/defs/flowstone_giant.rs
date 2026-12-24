use crate::helpers::*;
use crate::ids::FLOWSTONE_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Giant: {R}: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_GIANT,
        "Flowstone Giant",
        "{2}{R}{R}",
        &["Giant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(2, -2))
            .with_text("{R}: This creature gets +2/-2 until end of turn."),
    )
}
