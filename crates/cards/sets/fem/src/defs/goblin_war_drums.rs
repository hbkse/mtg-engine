use crate::helpers::*;
use crate::ids::GOBLIN_WAR_DRUMS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Goblin War Drums: Creatures you control have menace. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_WAR_DRUMS, "Goblin War Drums", "{2}{R}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Menace))
}
