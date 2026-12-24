use crate::helpers::*;
use crate::ids::SQUELCHING_LEECHES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Squelching Leeches: Squelching Leeches's power and toughness are each equal to the number of Swamps you control.
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp").you_control());
    CardDefinition::creature(
        SQUELCHING_LEECHES,
        "Squelching Leeches",
        "{2}{B}{B}",
        &["Leech"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: swamps(),
            toughness: swamps(),
        },
    ))
}
