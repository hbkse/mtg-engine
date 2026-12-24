use crate::helpers::*;
use crate::ids::FIERY_CONCLUSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fiery Conclusion: As an additional cost to cast this spell, sacrifice a creature.
// Fiery Conclusion deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_CONCLUSION, "Fiery Conclusion", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
