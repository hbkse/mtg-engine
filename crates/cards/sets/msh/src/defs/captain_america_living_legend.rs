use crate::ids::CAPTAIN_AMERICA_LIVING_LEGEND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, Predicate};

// Captain America, Living Legend: Vigilance
// Whenever a creature you control becomes tapped during your turn, if it's the first time that creature has become tapped this turn, untap it.
pub fn card() -> CardDefinition {
    // Rule 603.4.
    let first_time_tapped = ObjectFilter::creature().with(Predicate::EventsThisTurn {
        event: Box::new(EventFilter::new(EventKind::Tapped)),
        role: EventRole::Object,
        min: 1,
        max: Some(1),
        window: Window::ThisTurn,
    });
    CardDefinition::creature(
        CAPTAIN_AMERICA_LIVING_LEGEND,
        "Captain America, Living Legend",
        "{1}{W}{U}",
        &["Human", "Soldier", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::becomes_tapped(ObjectFilter::creature().you_control()),
            Condition::All(vec![
                Condition::YourTurn,
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: first_time_tapped,
                },
            ]),
            vec![],
            Effect::Untap(Objects::Triggering),
        )
        .with_text("Whenever a creature you control becomes tapped during your turn, if it's the first time that creature has become tapped this turn, untap it."),
    )
}
