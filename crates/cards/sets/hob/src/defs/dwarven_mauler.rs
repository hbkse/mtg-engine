use crate::ids::DWARVEN_MAULER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dwarven Mauler: Equip abilities you activate that target this creature cost {2} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_MAULER,
        "Dwarven Mauler",
        "{R}",
        &["Dwarf", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: Some(ObjectFilter::permanent().this()),
        equipment: None,
        amount: 2,
    }))
}
