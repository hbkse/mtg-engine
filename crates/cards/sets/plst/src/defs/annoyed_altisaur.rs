use crate::ids::ANNOYED_ALTISAUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Annoyed Altisaur: Reach, trample
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANNOYED_ALTISAUR,
        "Annoyed Altisaur",
        "{5}{G}{G}",
        &["Dinosaur"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(Ability::cascade())
}
