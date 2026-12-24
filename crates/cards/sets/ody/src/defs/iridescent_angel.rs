use crate::ids::IRIDESCENT_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Iridescent Angel: Flying, protection from each color
// Rule 702.16h: "from each color" is one protection per color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRIDESCENT_ANGEL,
        "Iridescent Angel",
        "{5}{W}{U}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::Green),
    ))
}
