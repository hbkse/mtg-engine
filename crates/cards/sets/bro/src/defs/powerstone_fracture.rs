use crate::helpers::*;
use crate::ids::POWERSTONE_FRACTURE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Powerstone Fracture: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POWERSTONE_FRACTURE, "Powerstone Fracture", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::Destroy(Objects::Target(0)),
        )
}
