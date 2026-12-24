use crate::helpers::*;
use crate::ids::MUTINY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mutiny: Target creature an opponent controls deals damage equal to its power to another target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MUTINY, "Mutiny", "{R}").spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target_or_its_controller(0))
                .different_from_target(0),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
