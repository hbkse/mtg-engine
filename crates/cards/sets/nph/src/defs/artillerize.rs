use crate::helpers::*;
use crate::ids::ARTILLERIZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Artillerize: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Artillerize deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTILLERIZE, "Artillerize", "{3}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(5, 0))
}
