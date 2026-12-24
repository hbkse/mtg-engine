use crate::ids::CRAW_GIANT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Craw Giant: Trample
// Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAW_GIANT,
        "Craw Giant",
        "{3}{G}{G}{G}{G}",
        &["Giant"],
        6,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::rampage(2))
}
