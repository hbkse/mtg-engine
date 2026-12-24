use crate::helpers::*;
use crate::ids::NISHOBA_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Nishoba Brawler: Trample
// Domain — Nishoba Brawler's power is equal to the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NISHOBA_BRAWLER,
        "Nishoba Brawler",
        "{1}{G}",
        &["Cat", "Warrior"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: domain(),
            toughness: Amount::Fixed(3),
        },
    ))
}
