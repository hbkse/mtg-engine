use crate::helpers::*;
use crate::ids::RECKLESS_ABANDON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reckless Abandon: As an additional cost to cast this spell, sacrifice a creature.
// Reckless Abandon deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_ABANDON, "Reckless Abandon", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
