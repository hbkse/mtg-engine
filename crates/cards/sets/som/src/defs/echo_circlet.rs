use crate::ids::ECHO_CIRCLET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Echo Circlet: Equipped creature can block an additional creature each combat.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ECHO_CIRCLET, "Echo Circlet", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::block_additional(1),
        }))
        .with_ability(Ability::equip("{1}"))
}
