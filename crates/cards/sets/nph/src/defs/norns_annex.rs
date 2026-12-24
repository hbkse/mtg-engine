use crate::helpers::*;
use crate::ids::NORNS_ANNEX;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Norn's Annex: ({W/P} can be paid with either {W} or 2 life.)
// Creatures can't attack you or planeswalkers you control unless their controller pays {W/P} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NORNS_ANNEX, "Norn's Annex", "{3}{W/P}{W/P}")
        // Rules 508.1h / 107.4f: each {W/P} may be paid with 2 life.
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{W/P}"))
                .or_planeswalkers(),
        ))
}
