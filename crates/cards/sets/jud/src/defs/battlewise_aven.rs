use crate::helpers::*;
use crate::ids::BATTLEWISE_AVEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Battlewise Aven: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEWISE_AVEN,
        "Battlewise Aven",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_keyword(Keyword::FirstStrike))
}
