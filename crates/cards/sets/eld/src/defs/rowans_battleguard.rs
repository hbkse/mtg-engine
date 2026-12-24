use crate::helpers::*;
use crate::ids::ROWANS_BATTLEGUARD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Rowan's Battleguard: First strike
// As long as you control a Rowan planeswalker, this creature gets +3/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWANS_BATTLEGUARD,
        "Rowan's Battleguard",
        "{3}{R}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Rowan"),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
