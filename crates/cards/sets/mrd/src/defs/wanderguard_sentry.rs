use crate::ids::WANDERGUARD_SENTRY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Wanderguard Sentry: When this creature enters, look at target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERGUARD_SENTRY,
        "Wanderguard Sentry",
        "{4}{U}",
        &["Drone"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature enters, look at target opponent's hand."),
    )
}
