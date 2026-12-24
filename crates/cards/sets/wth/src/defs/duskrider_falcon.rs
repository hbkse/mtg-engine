use crate::ids::DUSKRIDER_FALCON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Duskrider Falcon: Flying, protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKRIDER_FALCON,
        "Duskrider Falcon",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
