use crate::ids::IRONCLAW_ORCS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ironclaw Orcs: This creature can't block creatures with power 2 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRONCLAW_ORCS, "Ironclaw Orcs", "{1}{R}", &["Orc"], 2, 2)
        // Rule 509.1b: a restriction on blocking.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(2)),
        }))
}
