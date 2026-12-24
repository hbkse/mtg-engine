use crate::ids::MASTER_OF_DIVERSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Master of Diversion: Whenever this creature attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_DIVERSION,
        "Master of Diversion",
        "{2}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever this creature attacks, tap target creature defending player controls.",
        ),
    )
}
