use crate::ids::SLINKING_SERPENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Slinking Serpent: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLINKING_SERPENT,
        "Slinking Serpent",
        "{2}{U}{B}",
        &["Serpent"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
