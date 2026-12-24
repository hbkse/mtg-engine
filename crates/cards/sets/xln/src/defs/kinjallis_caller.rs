use crate::ids::KINJALLIS_CALLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kinjalli's Caller: Dinosaur spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINJALLIS_CALLER,
        "Kinjalli's Caller",
        "{W}",
        &["Human", "Cleric"],
        0,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
        ObjectFilter::spell().subtype("Dinosaur"),
        "{1}",
    )))
}
