use crate::ids::BLITZ_AUTOMATON;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::{CardDefinition, CardType};

// Blitz Automaton: Prototype {2}{R} — 3/2 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLITZ_AUTOMATON,
        "Blitz Automaton",
        "{7}",
        &["Construct"],
        6,
        4,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{R}", 3, 2)
    .with_keywords(&[Haste])
}
