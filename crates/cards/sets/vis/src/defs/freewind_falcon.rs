use crate::ids::FREEWIND_FALCON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Freewind Falcon: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREEWIND_FALCON,
        "Freewind Falcon",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
