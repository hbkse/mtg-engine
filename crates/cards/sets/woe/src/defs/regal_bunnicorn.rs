use crate::helpers::*;
use crate::ids::REGAL_BUNNICORN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Regal Bunnicorn: Regal Bunnicorn's power and toughness are each equal to the number of nonland permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_BUNNICORN,
        "Regal Bunnicorn",
        "{1}{W}",
        &["Rabbit", "Unicorn"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(nonland_permanent().you_control()),
            toughness: count(nonland_permanent().you_control()),
        },
    ))
}
