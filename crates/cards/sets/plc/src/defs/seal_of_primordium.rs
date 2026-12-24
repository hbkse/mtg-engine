use crate::ids::SEAL_OF_PRIMORDIUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seal of Primordium: Sacrifice this enchantment: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_PRIMORDIUM, "Seal of Primordium", "{1}{G}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this enchantment: Destroy target artifact or enchantment."),
    )
}
