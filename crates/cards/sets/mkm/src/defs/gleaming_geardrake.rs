use crate::helpers::*;
use crate::ids::GLEAMING_GEARDRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gleaming Geardrake: Flying
// When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice an artifact, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEAMING_GEARDRAKE,
        "Gleaming Geardrake",
        "{U}{R}",
        &["Drake"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you sacrifice an artifact, put a +1/+1 counter on this creature."),
    )
}
