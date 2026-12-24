use crate::helpers::*;
use crate::ids::MYSTIC_ZEALOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mystic Zealot: Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_ZEALOT,
        "Mystic Zealot",
        "{3}{W}",
        &["Human", "Nomad", "Mystic"],
        2,
        4,
    )
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_keyword(Keyword::Flying))
}
