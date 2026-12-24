use crate::ids::BENALISH_KNIGHT;
use mtg_engine_core::ability::Keyword::{FirstStrike, Flash};
use mtg_engine_core::card::CardDefinition;

// Benalish Knight: Flash (You may cast this spell any time you could cast an instant.)
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_KNIGHT,
        "Benalish Knight",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flash, FirstStrike])
}
