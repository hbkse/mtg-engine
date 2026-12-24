use crate::helpers::*;
use crate::ids::ASHENMOOR_COHORT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ashenmoor Cohort: This creature gets +1/+1 as long as you control another black creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHENMOOR_COHORT,
        "Ashenmoor Cohort",
        "{5}{B}",
        &["Elemental", "Warrior"],
        4,
        3,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Black).other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
