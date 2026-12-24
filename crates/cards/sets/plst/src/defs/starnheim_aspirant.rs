use crate::ids::STARNHEIM_ASPIRANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Starnheim Aspirant: Angel spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARNHEIM_ASPIRANT,
        "Starnheim Aspirant",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Angel"),
        amount: 2,
        per: None,
    }))
}
