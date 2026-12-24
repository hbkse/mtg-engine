use crate::helpers::*;
use crate::ids::PEACEKEEPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Peacekeeper: At the beginning of your upkeep, sacrifice this creature unless you pay {1}{W}.
// Creatures can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEACEKEEPER, "Peacekeeper", "{2}{W}", &["Human"], 1, 1)
        .with_ability(upkeep_sacrifice_unless_pay(
            "{1}{W}",
            "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{W}.",
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::CantAttack,
        }))
}
