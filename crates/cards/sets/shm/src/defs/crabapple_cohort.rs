use crate::helpers::*;
use crate::ids::CRABAPPLE_COHORT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crabapple Cohort: This creature gets +1/+1 as long as you control another green creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRABAPPLE_COHORT,
        "Crabapple Cohort",
        "{4}{G}",
        &["Treefolk", "Warrior"],
        4,
        4,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Green).other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
