use crate::ids::BUREAU_HEADMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bureau Headmaster: Equipment spells you cast cost {1} less to cast.
// Equip abilities you activate cost {1} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUREAU_HEADMASTER,
        "Bureau Headmaster",
        "{R}{W}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Equipment"),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: None,
        equipment: None,
        amount: 1,
    }))
}
