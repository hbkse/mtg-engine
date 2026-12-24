use crate::ids::AVEN_FARSEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Aven Farseer: Flying
// Whenever a permanent is turned face up, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FARSEER,
        "Aven Farseer",
        "{1}{W}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::permanent()),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a permanent is turned face up, put a +1/+1 counter on this creature."),
    )
}
