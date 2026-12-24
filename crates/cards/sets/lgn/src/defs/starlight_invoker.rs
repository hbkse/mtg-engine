use crate::helpers::*;
use crate::ids::STARLIGHT_INVOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Starlight Invoker: {7}{W}: You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARLIGHT_INVOKER,
        "Starlight Invoker",
        "{1}{W}",
        &["Human", "Cleric", "Mutant"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{7}{W}")], vec![], Effect::gain_life(5))
            .with_text("{7}{W}: You gain 5 life."),
    )
}
