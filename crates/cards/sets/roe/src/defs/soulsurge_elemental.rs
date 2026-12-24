use crate::helpers::*;
use crate::ids::SOULSURGE_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Soulsurge Elemental: First strike
// Soulsurge Elemental's power is equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULSURGE_ELEMENTAL,
        "Soulsurge Elemental",
        "{3}{R}",
        &["Elemental"],
        0,
        1,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(1),
        },
    ))
}
