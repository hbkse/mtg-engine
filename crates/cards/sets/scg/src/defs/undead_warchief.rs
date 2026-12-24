use crate::helpers::*;
use crate::ids::UNDEAD_WARCHIEF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Undead Warchief: Zombie spells you cast cost {1} less to cast.
// Zombie creatures you control get +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_WARCHIEF,
        "Undead Warchief",
        "{2}{B}{B}",
        &["Zombie"],
        1,
        1,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Zombie"),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Zombie"),
        2,
        1,
    ))
}
