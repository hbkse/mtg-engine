use crate::helpers::*;
use crate::ids::WORTHY_COST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Worthy Cost: As an additional cost to cast this spell, sacrifice a creature.
// Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORTHY_COST, "Worthy Cost", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::exile(Objects::Target(0)),
        )
}
