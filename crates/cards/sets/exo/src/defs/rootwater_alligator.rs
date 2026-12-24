use crate::ids::ROOTWATER_ALLIGATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rootwater Alligator: Sacrifice a Forest: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_ALLIGATOR,
        "Rootwater Alligator",
        "{3}{G}",
        &["Crocodile"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Forest").you_control(),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice a Forest: Regenerate this creature."),
    )
}
