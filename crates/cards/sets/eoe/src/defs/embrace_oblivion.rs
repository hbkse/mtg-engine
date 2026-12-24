use crate::helpers::*;
use crate::ids::EMBRACE_OBLIVION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Embrace Oblivion: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Destroy target creature or Spacecraft.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMBRACE_OBLIVION, "Embrace Oblivion", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(Creature),
                ObjectFilter::permanent().subtype("Spacecraft"),
            ]))],
            Effect::Destroy(Objects::Target(0)),
        )
}
