use crate::ids::SONIC_SEIZURE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sonic Seizure: As an additional cost to cast this spell, discard a card at random.
// Sonic Seizure deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SONIC_SEIZURE, "Sonic Seizure", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardAtRandom))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
