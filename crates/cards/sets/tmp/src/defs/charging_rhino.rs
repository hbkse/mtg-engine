use crate::ids::CHARGING_RHINO;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Charging Rhino: This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_RHINO,
        "Charging Rhino",
        "{3}{G}{G}",
        &["Rhino"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
