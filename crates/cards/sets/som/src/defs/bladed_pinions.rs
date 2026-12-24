use crate::ids::BLADED_PINIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bladed Pinions: Equipped creature has flying and first strike.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLADED_PINIONS, "Bladed Pinions", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
        .with_ability(Ability::equip("{2}"))
}
