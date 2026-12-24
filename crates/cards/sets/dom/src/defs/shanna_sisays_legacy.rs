use crate::helpers::*;
use crate::ids::SHANNA_SISAYS_LEGACY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shanna, Sisay's Legacy: Shanna can't be the target of abilities your opponents control.
// Shanna gets +1/+1 for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANNA_SISAYS_LEGACY,
        "Shanna, Sisay's Legacy",
        "{G}{W}",
        &["Human", "Warrior"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: None,
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creatures_you_control()),
        toughness: count(creatures_you_control()),
    }))
}
