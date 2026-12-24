use crate::ids::UNIVERSAL_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Universal Automaton: Changeling (This card is every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNIVERSAL_AUTOMATON,
        "Universal Automaton",
        "{1}",
        &["Shapeshifter"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Changeling])
}
