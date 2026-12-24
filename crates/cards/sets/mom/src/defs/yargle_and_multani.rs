use crate::ids::YARGLE_AND_MULTANI;
use mtg_engine_core::card::CardDefinition;

// Yargle and Multani:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YARGLE_AND_MULTANI,
        "Yargle and Multani",
        "{3}{B}{B}{G}",
        &["Frog", "Spirit", "Elemental"],
        18,
        6,
    )
    .legendary()
}
