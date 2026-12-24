use crate::ids::KHORVATH_BRIGHTFLAME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Khorvath Brightflame: Partner with Sylvia Brightspear (When this creature enters, target player may put Sylvia into their hand from their library, then shuffle.)
// Flying, haste
// Knights your team controls have flying and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHORVATH_BRIGHTFLAME,
        "Khorvath Brightflame",
        "{5}{R}",
        &["Dragon"],
        3,
        4,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Sylvia Brightspear")
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Knight").you_control(),
        Keyword::Flying,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Knight").you_control(),
        Keyword::Haste,
    ))
}
