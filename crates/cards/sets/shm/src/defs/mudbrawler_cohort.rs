use crate::helpers::*;
use crate::ids::MUDBRAWLER_COHORT;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mudbrawler Cohort: Haste
// This creature gets +1/+1 as long as you control another red creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUDBRAWLER_COHORT,
        "Mudbrawler Cohort",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Red).other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
