use crate::ids::FENCING_ACE;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::card::CardDefinition;

// Fencing Ace: Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FENCING_ACE,
        "Fencing Ace",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
}
