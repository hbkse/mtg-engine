use crate::helpers::*;
use crate::ids::SEAL_OF_CLEANSING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seal of Cleansing: Sacrifice this enchantment: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_CLEANSING, "Seal of Cleansing", "{1}{W}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this enchantment: Destroy target artifact or enchantment."),
    )
}
