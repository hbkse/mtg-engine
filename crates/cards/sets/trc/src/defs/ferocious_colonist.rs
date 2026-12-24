use crate::ids::FEROCIOUS_COLONIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ferocious Colonist: Double strike
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEROCIOUS_COLONIST,
        "Ferocious Colonist",
        "{1}{R}",
        &["Klingon", "Citizen"],
        0,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::melee())
}
