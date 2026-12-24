use crate::helpers::*;
use crate::ids::COSMOGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Cosmogoyf: Cosmogoyf's power is equal to the number of cards you own in exile and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    let exiled = || count(ObjectFilter::card_in_exile().you_own());
    CardDefinition::creature(
        COSMOGOYF,
        "Cosmogoyf",
        "{B}{G}",
        &["Elemental", "Lhurgoyf"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: exiled(),
            toughness: Amount::Plus(Box::new(exiled()), 1),
        },
    ))
}
