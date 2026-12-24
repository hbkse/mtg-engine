use crate::helpers::*;
use crate::ids::REBBEC_ARCHITECT_OF_ASCENSION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rebbec, Architect of Ascension: Artifacts you control have protection from each mana value among artifacts you control.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let your_artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(
        REBBEC_ARCHITECT_OF_ASCENSION,
        "Rebbec, Architect of Ascension",
        "{3}{W}",
        &["Human", "Artificer"],
        3,
        4,
    )
    .legendary()
    // Rule 702.16: each mana value at once: what has the mana value of one
    // of your artifacts is what they're protected from.
    .with_ability(have(
        your_artifacts(),
        Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).same_mana_value_as(your_artifacts()),
        ),
    ))
    .with_keywords(&[Keyword::Partner])
}
