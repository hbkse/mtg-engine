use crate::helpers::*;
use crate::ids::GOLIATH_TRUCK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goliath Truck: Stowage — Whenever this Vehicle attacks, put two +1/+1 counters on another target attacking creature.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLIATH_TRUCK, "Goliath Truck", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().other(),
                )],
                plus_one(Objects::Target(0), 2),
            )
            .with_text("Stowage — Whenever this Vehicle attacks, put two +1/+1 counters on another target attacking creature."),
        )
        .with_ability(Ability::crew(2))
}
