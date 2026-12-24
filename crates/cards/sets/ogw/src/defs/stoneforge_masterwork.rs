use crate::helpers::*;
use crate::ids::STONEFORGE_MASTERWORK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Stoneforge Masterwork: Equipped creature gets +1/+1 for each other creature you control that shares a creature type with it.
// Equip {2}
pub fn card() -> CardDefinition {
    let sharing = || {
        count(
            creatures_you_control()
                .shares(SharedQuality::CreatureType, ObjectFilter::attached())
                .except(ObjectFilter::attached()),
        )
    };
    CardDefinition::equipment(STONEFORGE_MASTERWORK, "Stoneforge Masterwork", "{1}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: sharing(),
            toughness: sharing(),
        }))
}
