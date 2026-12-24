use crate::helpers::*;
use crate::ids::SQUAWKROASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Squawkroaster: Double strike
// Vivid — Squawkroaster's power is equal to the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUAWKROASTER,
        "Squawkroaster",
        "{3}{R}",
        &["Elemental"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::DoubleStrike])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: vivid(),
            toughness: Amount::Fixed(4),
        },
    ))
}
