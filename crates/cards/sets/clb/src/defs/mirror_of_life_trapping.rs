use crate::helpers::*;
use crate::ids::MIRROR_OF_LIFE_TRAPPING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Mirror of Life Trapping: Whenever a creature enters, if it was cast, exile it, then return all other permanent cards exiled with this artifact to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_OF_LIFE_TRAPPING, "Mirror of Life Trapping", "{4}").with_ability(
        Ability::triggered_if(
            Trigger::enters(ObjectFilter::creature()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).was_cast(),
            },
            vec![],
            Effect::seq(vec![
                // Rule 607.2a.
                Effect::ExileWithSource(Objects::Matching(
                    ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                ))
                .named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        permanent_card(FilterZone::Exile)
                            .exiled_with_source()
                            .other_than(Objects::named("exiled")),
                    ),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Whenever a creature enters, if it was cast, exile it, then return all other permanent cards exiled with this artifact to the battlefield under their owners' control."),
    )
}
