use crate::helpers::*;
use crate::ids::WICKED_REWARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wicked Reward: As an additional cost to cast this spell, sacrifice a creature.
// Target creature gets +4/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WICKED_REWARD, "Wicked Reward", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 2))
}
