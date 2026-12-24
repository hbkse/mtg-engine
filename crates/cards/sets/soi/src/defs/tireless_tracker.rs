use crate::helpers::*;
use crate::ids::TIRELESS_TRACKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tireless Tracker: Landfall — Whenever a land you control enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIRELESS_TRACKER,
        "Tireless Tracker",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::investigate())
            .with_text("Landfall — Whenever a land you control enters, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you sacrifice a Clue, put a +1/+1 counter on this creature."),
    )
}
