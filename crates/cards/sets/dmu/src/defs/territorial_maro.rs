use crate::helpers::*;
use crate::ids::TERRITORIAL_MARO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Territorial Maro: Domain — Territorial Maro's power and toughness are each equal to twice the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    let twice = || Amount::Scaled(Box::new(domain()), 2);
    CardDefinition::creature(
        TERRITORIAL_MARO,
        "Territorial Maro",
        "{4}{G}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: twice(),
            toughness: twice(),
        },
    ))
}
