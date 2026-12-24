use crate::ids::SONIC_BURST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sonic Burst: As an additional cost to cast this spell, discard a card at random.
// Sonic Burst deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SONIC_BURST, "Sonic Burst", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardAtRandom))
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
