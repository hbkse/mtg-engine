use crate::ids::DEFT_DUELIST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Deft Duelist: First strike
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFT_DUELIST,
        "Deft Duelist",
        "{W}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Shroud])
}
