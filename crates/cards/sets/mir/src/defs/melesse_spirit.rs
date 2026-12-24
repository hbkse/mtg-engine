use crate::ids::MELESSE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Melesse Spirit: Flying, protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELESSE_SPIRIT,
        "Melesse Spirit",
        "{3}{W}{W}",
        &["Angel", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
