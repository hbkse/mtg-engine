use crate::helpers::*;
use crate::ids::BEASTS_OF_BOGARDAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Beasts of Bogardan: Protection from red
// This creature gets +1/+1 as long as an opponent controls a nontoken white permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEASTS_OF_BOGARDAN,
        "Beasts of Bogardan",
        "{4}{R}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .color(Color::White)
                .token(false)
                .opponent_controls(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
