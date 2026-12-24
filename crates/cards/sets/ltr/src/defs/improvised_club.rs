use crate::helpers::*;
use crate::ids::IMPROVISED_CLUB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Improvised Club: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Improvised Club deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPROVISED_CLUB, "Improvised Club", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
