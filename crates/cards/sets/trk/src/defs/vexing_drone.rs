use crate::ids::VEXING_DRONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vexing Drone: When this creature enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_DRONE, "Vexing Drone", "{1}{W}", &["Borg"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls(),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("When this creature enters, tap target creature an opponent controls."),
        )
}
