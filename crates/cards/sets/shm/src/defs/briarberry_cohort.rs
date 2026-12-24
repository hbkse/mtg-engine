use crate::helpers::*;
use crate::ids::BRIARBERRY_COHORT;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Briarberry Cohort: Flying
// This creature gets +1/+1 as long as you control another blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARBERRY_COHORT,
        "Briarberry Cohort",
        "{1}{U}",
        &["Faerie", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Blue).other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
