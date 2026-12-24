use crate::ids::SURGING_SENTINELS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Surging Sentinels: First strike
// Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURGING_SENTINELS,
        "Surging Sentinels",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ripple(4))
}
