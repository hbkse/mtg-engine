use crate::ids::MISTMEADOW_SKULK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mistmeadow Skulk: Lifelink, protection from mana value 3 or greater
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTMEADOW_SKULK,
        "Mistmeadow Skulk",
        "{1}{W}",
        &["Kithkin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    // Rule 702.16.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).min_mana_value(3),
    ))
}
