use crate::helpers::*;
use crate::ids::METEOR_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Meteor Golem: When this creature enters, destroy target nonland permanent an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(METEOR_GOLEM, "Meteor Golem", "{7}", &["Golem"], 3, 3)
        .also_type(Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "When this creature enters, destroy target nonland permanent an opponent controls.",
            ),
        )
}
