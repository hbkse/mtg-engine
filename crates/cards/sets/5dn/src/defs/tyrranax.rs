use crate::helpers::*;
use crate::ids::TYRRANAX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tyrranax: {1}{G}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRRANAX,
        "Tyrranax",
        "{4}{G}{G}",
        &["Dinosaur", "Beast"],
        5,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::pump_self(-1, 1))
            .with_text("{1}{G}: This creature gets -1/+1 until end of turn."),
    )
}
