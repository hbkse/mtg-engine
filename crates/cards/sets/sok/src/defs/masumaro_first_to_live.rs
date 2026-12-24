use crate::helpers::*;
use crate::ids::MASUMARO_FIRST_TO_LIVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Masumaro, First to Live: Masumaro's power and toughness are each equal to twice the number of cards in your hand.
pub fn card() -> CardDefinition {
    let twice = || Amount::Scaled(Box::new(cards_in_your_hand()), 2);
    CardDefinition::creature(
        MASUMARO_FIRST_TO_LIVE,
        "Masumaro, First to Live",
        "{3}{G}{G}{G}",
        &["Spirit"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: twice(),
            toughness: twice(),
        },
    ))
}
