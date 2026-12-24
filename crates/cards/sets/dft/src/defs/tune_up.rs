use crate::helpers::*;
use crate::ids::TUNE_UP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tune Up: Return target artifact card from your graveyard to the battlefield. If it's a Vehicle, it becomes an artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TUNE_UP, "Tune Up", "{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_own(),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Rule 611.2a: no duration, so it stays a creature for as long
            // as the Vehicle stays on the battlefield.
            Effect::when(
                Condition::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::permanent().subtype("Vehicle"),
                },
                becomes_artifact_creature(Objects::named("entered"), false),
            ),
        ]),
    )
}
