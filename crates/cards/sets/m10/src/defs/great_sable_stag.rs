use crate::ids::GREAT_SABLE_STAG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Great Sable Stag: This spell can't be countered.
// Protection from blue and from black (This creature can't be blocked, targeted, dealt damage, or enchanted by anything blue or black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_SABLE_STAG,
        "Great Sable Stag",
        "{1}{G}{G}",
        &["Elk"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    // Rule 702.16g: "from blue and from black" is two protection abilities.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
