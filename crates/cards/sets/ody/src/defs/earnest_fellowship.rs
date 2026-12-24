use crate::helpers::*;
use crate::ids::EARNEST_FELLOWSHIP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Earnest Fellowship: Each creature has protection from each of its colors.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EARNEST_FELLOWSHIP, "Earnest Fellowship", "{1}{W}")
        // "Its colors" are those of the creature that has the ability, judged
        // continuously.
        .with_ability(have(
            ObjectFilter::creature(),
            Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any)
                    .shares(SharedQuality::Color, ObjectFilter::attached_self()),
            ),
        ))
}
