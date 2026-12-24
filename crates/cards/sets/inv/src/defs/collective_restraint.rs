use crate::helpers::*;
use crate::ids::COLLECTIVE_RESTRAINT;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Collective Restraint: Domain — Creatures can't attack you unless their controller pays {X} for each creature they control that's attacking you, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLLECTIVE_RESTRAINT, "Collective Restraint", "{3}{U}")
        // Rules 508.1h / 107.3c: the text defines X.
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{X}"))
                .with_x_is(domain()),
        ))
}
