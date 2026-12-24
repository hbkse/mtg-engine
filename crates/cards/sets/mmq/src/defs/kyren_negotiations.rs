use crate::helpers::*;
use crate::ids::KYREN_NEGOTIATIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kyren Negotiations: Tap an untapped creature you control: This enchantment deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KYREN_NEGOTIATIONS, "Kyren Negotiations", "{2}{R}{R}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control(), 1)],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("Tap an untapped creature you control: This enchantment deals 1 damage to target player or planeswalker."),
    )
}
