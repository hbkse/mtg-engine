use crate::ids::FIRE_FIELD_OGRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Fire-Field Ogre: First strike
// Unearth {U}{B}{R} ({U}{B}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_FIELD_OGRE,
        "Fire-Field Ogre",
        "{1}{U}{B}{R}",
        &["Ogre", "Mutant"],
        4,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::unearth("{U}{B}{R}"))
}
