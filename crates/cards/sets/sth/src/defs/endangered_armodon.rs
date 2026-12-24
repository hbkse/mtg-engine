use crate::helpers::*;
use crate::ids::ENDANGERED_ARMODON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Endangered Armodon: When you control a creature with toughness 2 or less, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDANGERED_ARMODON,
        "Endangered Armodon",
        "{2}{G}{G}",
        &["Elephant"],
        4,
        5,
    )
    // Rule 603.8: a state trigger.
    .with_ability(
        Ability::triggered(
            Trigger::State(one_exists(creatures_you_control().max_toughness(2))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text(
            "When you control a creature with toughness 2 or less, sacrifice this creature.",
        ),
    )
}
