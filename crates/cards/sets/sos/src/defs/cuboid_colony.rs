use crate::ids::CUBOID_COLONY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Cuboid Colony: Flash
// Flying, trample
// Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUBOID_COLONY, "Cuboid Colony", "{G}{U}", &["Insect"], 1, 1)
        .with_keywords(&[Flash, Flying, Trample])
        .with_ability(Ability::increment())
}
