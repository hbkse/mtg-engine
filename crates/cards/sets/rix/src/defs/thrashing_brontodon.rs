use crate::helpers::*;
use crate::ids::THRASHING_BRONTODON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thrashing Brontodon: {1}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHING_BRONTODON,
        "Thrashing Brontodon",
        "{1}{G}{G}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
