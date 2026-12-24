use crate::ids::TOCATLI_HONOR_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Tocatli Honor Guard: Creatures entering don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOCATLI_HONOR_GUARD,
        "Tocatli Honor Guard",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::entering_doesnt_trigger(
        ObjectFilter::creature(),
    )))
}
