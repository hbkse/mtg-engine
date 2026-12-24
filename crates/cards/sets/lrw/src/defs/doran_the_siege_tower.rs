use crate::ids::DORAN_THE_SIEGE_TOWER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Doran, the Siege Tower: Each creature assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DORAN_THE_SIEGE_TOWER,
        "Doran, the Siege Tower",
        "{W}{B}{G}",
        &["Treefolk", "Shaman"],
        0,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::creature(),
        },
    ))
}
