use crate::helpers::*;
use crate::ids::NIGHTMARE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nightmare: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Nightmare's power and toughness are each equal to the number of Swamps you control.
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp").you_control());
    CardDefinition::creature(
        NIGHTMARE,
        "Nightmare",
        "{5}{B}",
        &["Nightmare", "Horse"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: swamps(),
            toughness: swamps(),
        },
    ))
}
