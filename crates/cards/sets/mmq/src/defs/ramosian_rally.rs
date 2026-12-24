use crate::helpers::*;
use crate::ids::RAMOSIAN_RALLY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Ramosian Rally: If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost.
// Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAMOSIAN_RALLY, "Ramosian Rally", "{3}{W}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Plains"),
                1,
            )),
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(vec![], pump_team(1, 1))
}
