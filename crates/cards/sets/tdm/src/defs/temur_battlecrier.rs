use crate::helpers::*;
use crate::ids::TEMUR_BATTLECRIER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Temur Battlecrier: During your turn, spells you cast cost {1} less to cast for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMUR_BATTLECRIER,
        "Temur Battlecrier",
        "{G}{U}{R}",
        &["Orc", "Ranger"],
        4,
        3,
    )
    // Rule 118.7a.
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 1,
            per: Some(creatures_you_control().min_power(4)),
        },
    ))
}
