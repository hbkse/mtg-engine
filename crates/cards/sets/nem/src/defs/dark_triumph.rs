use crate::helpers::*;
use crate::ids::DARK_TRIUMPH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Dark Triumph: If you control a Swamp, you may sacrifice a creature rather than pay this spell's mana cost.
// Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_TRIUMPH, "Dark Triumph", "{4}{B}")
        .spell(vec![], pump_team(2, 0))
        // Rule 118.9: an alternative cost, allowed while you control a Swamp.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Swamp"))),
            additional: vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            spend_only_mana_from: None,
        })
}
