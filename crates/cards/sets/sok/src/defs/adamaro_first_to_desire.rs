use crate::helpers::*;
use crate::ids::ADAMARO_FIRST_TO_DESIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Adamaro, First to Desire: Adamaro's power and toughness are each equal to the number of cards in the hand of the opponent with the most cards in hand.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent));
    CardDefinition::creature(
        ADAMARO_FIRST_TO_DESIRE,
        "Adamaro, First to Desire",
        "{1}{R}{R}",
        &["Spirit"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
}
