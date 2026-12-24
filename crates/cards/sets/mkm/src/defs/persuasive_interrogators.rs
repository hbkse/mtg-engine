use crate::ids::PERSUASIVE_INTERROGATORS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Persuasive Interrogators: When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, target opponent gets two poison counters. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERSUASIVE_INTERROGATORS,
        "Persuasive Interrogators",
        "{4}{B}{B}",
        &["Gorgon", "Detective"],
        5,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![TargetSpec::opponent()],
            Effect::poison_counters(PlayerRef::Target(0), 2),
        )
        .with_text("Whenever you sacrifice a Clue, target opponent gets two poison counters."),
    )
}
