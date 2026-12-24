use crate::helpers::*;
use crate::ids::ROUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rouse: If you control a Swamp, you may pay 2 life rather than pay this spell's mana cost.
// Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROUSE, "Rouse", "{1}{B}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Swamp"),
                1,
            )),
            additional: vec![Cost::PayLife(2)],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 0))
}
