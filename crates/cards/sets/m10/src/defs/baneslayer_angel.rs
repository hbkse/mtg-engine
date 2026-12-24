use crate::ids::BANESLAYER_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Baneslayer Angel: Flying, first strike, lifelink, protection from Demons and from Dragons
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANESLAYER_ANGEL,
        "Baneslayer Angel",
        "{3}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Flying, FirstStrike, Lifelink])
    // Rule 702.16g: one protection ability per quality.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Demon"),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
    ))
}
