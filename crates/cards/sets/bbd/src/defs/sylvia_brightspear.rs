use crate::ids::SYLVIA_BRIGHTSPEAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sylvia Brightspear: Partner with Khorvath Brightflame (When this creature enters, target player may put Khorvath into their hand from their library, then shuffle.)
// Double strike
// Dragons your team controls have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVIA_BRIGHTSPEAR,
        "Sylvia Brightspear",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Khorvath Brightflame")
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Dragon").you_control(),
        Keyword::DoubleStrike,
    ))
}
