use crate::ids::BRASSCLAW_ORCS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Brassclaw Orcs: This creature can't block creatures with power 2 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRASSCLAW_ORCS, "Brassclaw Orcs", "{2}{R}", &["Orc"], 3, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(2)),
        }))
}
