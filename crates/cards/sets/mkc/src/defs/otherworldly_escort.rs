use crate::helpers::*;
use crate::ids::OTHERWORLDLY_ESCORT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Otherworldly Escort: Flash
// When this creature dies, if it's not a Spirit, return it to the battlefield under its owner's control with four charge counters on it. It's a Spirit Detective. (It's no longer a Human.)
// {1}{W}, {T}, Remove a charge counter from this creature: Destroy target creature that dealt damage to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OTHERWORLDLY_ESCORT,
        "Otherworldly Escort",
        "{3}{W}",
        &["Human", "Detective"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::attached_self()),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Spirit"),
            })),
            vec![],
            Effect::seq(vec![
                // Rule 611.2e: a Spirit Detective, and no longer a Human, as
                // it enters (205.1a).
                Effect::EntersWith {
                    what: Objects::Triggering,
                    changes: CharacteristicChanges {
                        set_subtypes: Some(strings(&["Spirit", "Detective"])),
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(named("charge"), Amount::Fixed(4))],
                },
            ]),
        )
        .with_text("When this creature dies, if it's not a Spirit, return it to the battlefield under its owner's control with four charge counters on it. It's a Spirit Detective. (It's no longer a Human.)"),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{W}"),
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 1,
                },
            ],
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::EventsThisTurn {
                    event: Box::new(EventFilter::player_dealt_damage(Who::You, None)),
                    role: EventRole::Source,
                    min: 1,
                    max: None,
                    window: Window::ThisTurn,
                },
            ))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}, Remove a charge counter from this creature: Destroy target creature that dealt damage to you this turn."),
    )
}
