use crate::helpers::*;
use crate::ids::WAKE_OF_VULTURES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wake of Vultures: Flying
// {1}{B}, Sacrifice a creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKE_OF_VULTURES,
        "Wake of Vultures",
        "{3}{B}",
        &["Bird"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}, Sacrifice a creature: Regenerate this creature."),
    )
}
