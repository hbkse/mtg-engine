use crate::helpers::*;
use crate::ids::SUMALA_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Sumala Sentry: Reach
// Whenever a face-down permanent you control is turned face up, put a +1/+1 counter on it and a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUMALA_SENTRY, "Sumala Sentry", "{G}{W}", &["Elf", "Archer"], 1, 3)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(ObjectFilter::permanent().you_control()),
                ),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::Triggering),
                    plus_one_counter(Objects::This),
                ]),
            )
            .with_text("Whenever a face-down permanent you control is turned face up, put a +1/+1 counter on it and a +1/+1 counter on this creature."),
        )
}
