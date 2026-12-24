use crate::ids::DEFENSE_GRID;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Defense Grid: Each spell costs {3} more to cast except during its controller's turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEFENSE_GRID, "Defense Grid", "{2}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().with(Predicate::Not(Box::new(Predicate::Controller(
                ControllerFilter::ActivePlayer,
            )))),
            amount: 3,
        },
    ))
}
