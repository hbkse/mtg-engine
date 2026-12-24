use crate::helpers::*;
use crate::ids::MYSTIC_PENITENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mystic Penitent: Vigilance
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_PENITENT,
        "Mystic Penitent",
        "{W}",
        &["Human", "Nomad", "Mystic"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_keyword(Keyword::Flying))
}
