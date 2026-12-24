use crate::helpers::*;
use crate::ids::BONE_SPLINTERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bone Splinters: As an additional cost to cast this spell, sacrifice a creature.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONE_SPLINTERS, "Bone Splinters", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
