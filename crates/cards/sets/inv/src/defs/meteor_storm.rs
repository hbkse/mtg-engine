use crate::helpers::*;
use crate::ids::METEOR_STORM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Meteor Storm: {2}{R}{G}, Discard two cards at random: This enchantment deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(METEOR_STORM, "Meteor Storm", "{R}{G}").with_ability(
        Ability::activated(
            vec![mana("{2}{R}{G}"), Cost::DiscardCardsAtRandom(2)],
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("{2}{R}{G}, Discard two cards at random: This enchantment deals 4 damage to any target."),
    )
}
