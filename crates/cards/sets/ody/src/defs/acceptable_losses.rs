use crate::ids::ACCEPTABLE_LOSSES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Acceptable Losses: As an additional cost to cast this spell, discard a card at random.
// Acceptable Losses deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACCEPTABLE_LOSSES, "Acceptable Losses", "{3}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardAtRandom))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
