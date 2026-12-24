use crate::helpers::*;
use crate::ids::CRUSADING_KNIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Crusading Knight: Protection from black
// This creature gets +1/+1 for each Swamp your opponents control.
pub fn card() -> CardDefinition {
    let swamps = || {
        count(
            ObjectFilter::permanent()
                .subtype("Swamp")
                .opponent_controls(),
        )
    };
    CardDefinition::creature(
        CRUSADING_KNIGHT,
        "Crusading Knight",
        "{2}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: swamps(),
        toughness: swamps(),
    }))
}
