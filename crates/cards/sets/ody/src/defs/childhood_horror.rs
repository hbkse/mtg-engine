use crate::helpers::*;
use crate::ids::CHILDHOOD_HORROR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Childhood Horror: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILDHOOD_HORROR,
        "Childhood Horror",
        "{3}{B}",
        &["Horror"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_pump(2, 2))
    .with_ability(threshold_cant_block())
}
