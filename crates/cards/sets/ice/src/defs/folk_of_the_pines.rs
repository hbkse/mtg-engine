use crate::helpers::*;
use crate::ids::FOLK_OF_THE_PINES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Folk of the Pines: {1}{G}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOLK_OF_THE_PINES,
        "Folk of the Pines",
        "{4}{G}",
        &["Dryad"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{G}: This creature gets +1/+0 until end of turn."),
    )
}
