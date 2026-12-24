use crate::ids::SANDBAR_CROCODILE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sandbar Crocodile: Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDBAR_CROCODILE,
        "Sandbar Crocodile",
        "{4}{U}",
        &["Crocodile"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Phasing])
}
