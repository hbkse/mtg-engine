use crate::ids::GRIFFNAUT_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Griffnaut Tracker: Flying
// When this creature enters, exile up to two target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIFFNAUT_TRACKER,
        "Griffnaut Tracker",
        "{3}{W}",
        &["Human", "Detective"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
            ]),
        )
        .with_text(
            "When this creature enters, exile up to two target cards from a single graveyard.",
        ),
    )
}
