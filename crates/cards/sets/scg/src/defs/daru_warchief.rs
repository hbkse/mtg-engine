use crate::helpers::*;
use crate::ids::DARU_WARCHIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Daru Warchief: Soldier spells you cast cost {1} less to cast.
// Soldier creatures you control get +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_WARCHIEF,
        "Daru Warchief",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Soldier"),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::anthem(
        creatures_of_type("Soldier").you_control(),
        1,
        2,
    ))
}
