use crate::helpers::*;
use crate::ids::BALLYNOCK_COHORT;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ballynock Cohort: First strike
// This creature gets +1/+1 as long as you control another white creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLYNOCK_COHORT,
        "Ballynock Cohort",
        "{2}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::White).other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
