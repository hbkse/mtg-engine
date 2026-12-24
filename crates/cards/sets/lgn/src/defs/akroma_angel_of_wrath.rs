use crate::ids::AKROMA_ANGEL_OF_WRATH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Akroma, Angel of Wrath: Flying, first strike, vigilance, trample, haste, protection from black and from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROMA_ANGEL_OF_WRATH,
        "Akroma, Angel of Wrath",
        "{5}{W}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ])
    // Rule 702.16: one protection from black and from red.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .color(Color::Black)
            .color(Color::Red),
    ))
}
