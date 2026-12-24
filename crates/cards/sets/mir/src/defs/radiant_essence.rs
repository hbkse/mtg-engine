use crate::helpers::*;
use crate::ids::RADIANT_ESSENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Radiant Essence: This creature gets +1/+2 as long as an opponent controls a black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADIANT_ESSENCE,
        "Radiant Essence",
        "{1}{G}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .color(Color::Black)
                .opponent_controls(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
}
