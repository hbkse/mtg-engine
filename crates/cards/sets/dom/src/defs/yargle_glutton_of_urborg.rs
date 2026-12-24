use crate::ids::YARGLE_GLUTTON_OF_URBORG;
use mtg_engine_core::card::CardDefinition;

// Yargle, Glutton of Urborg:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YARGLE_GLUTTON_OF_URBORG,
        "Yargle, Glutton of Urborg",
        "{4}{B}",
        &["Frog", "Spirit"],
        9,
        3,
    )
    .legendary()
}
