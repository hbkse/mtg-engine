use crate::helpers::*;
use crate::ids::SCION_OF_THE_WILD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Scion of the Wild: Scion of the Wild's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_THE_WILD,
        "Scion of the Wild",
        "{1}{G}{G}",
        &["Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
}
