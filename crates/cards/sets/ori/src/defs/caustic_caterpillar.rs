use crate::helpers::*;
use crate::ids::CAUSTIC_CATERPILLAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Caustic Caterpillar: {1}{G}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAUSTIC_CATERPILLAR,
        "Caustic Caterpillar",
        "{G}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{G}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
