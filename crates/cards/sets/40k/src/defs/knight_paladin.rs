use crate::helpers::*;
use crate::ids::KNIGHT_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Knight Paladin: Trample
// Rapid-fire Battle Cannon — When this Vehicle enters, it deals 4 damage to each opponent.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KNIGHT_PALADIN, "Knight Paladin", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], damage_each_opponent(4))
                .with_text("Rapid-fire Battle Cannon — When this Vehicle enters, it deals 4 damage to each opponent."),
        )
        .with_ability(Ability::crew(1))
}
