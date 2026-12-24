use crate::helpers::*;
use crate::ids::INSPIRED_INSURGENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inspired Insurgent: {1}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRED_INSURGENT,
        "Inspired Insurgent",
        "{1}{W}",
        &["Human", "Peasant", "Ally"],
        2,
        2,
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
