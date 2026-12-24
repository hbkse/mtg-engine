use crate::ids::GILACORN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gilacorn: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILACORN, "Gilacorn", "{B}", &["Lizard"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
}
