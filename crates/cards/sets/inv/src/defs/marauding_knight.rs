use crate::helpers::*;
use crate::ids::MARAUDING_KNIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Marauding Knight: Protection from white
// This creature gets +1/+1 for each Plains your opponents control.
pub fn card() -> CardDefinition {
    let plains = || {
        count(
            ObjectFilter::permanent()
                .subtype("Plains")
                .opponent_controls(),
        )
    };
    CardDefinition::creature(
        MARAUDING_KNIGHT,
        "Marauding Knight",
        "{2}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: plains(),
        toughness: plains(),
    }))
}
