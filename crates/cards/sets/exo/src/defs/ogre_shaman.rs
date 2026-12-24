use crate::helpers::*;
use crate::ids::OGRE_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ogre Shaman: {2}, Discard a card at random: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_SHAMAN,
        "Ogre Shaman",
        "{3}{R}{R}",
        &["Ogre", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardAtRandom],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{2}, Discard a card at random: This creature deals 2 damage to any target."),
    )
}
