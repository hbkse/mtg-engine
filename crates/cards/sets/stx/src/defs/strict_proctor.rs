use crate::helpers::*;
use crate::ids::STRICT_PROCTOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Strict Proctor: Flying
// Whenever a permanent entering causes a triggered ability to trigger, counter that ability unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRICT_PROCTOR,
        "Strict Proctor",
        "{1}{W}",
        &["Spirit", "Cleric"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityTriggered).with(EventPredicate::CausedBy {
                    kind: EventKind::Entered,
                    about_source: false,
                }),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
            },
        )
        .with_text("Whenever a permanent entering causes a triggered ability to trigger, counter that ability unless its controller pays {2}."),
    )
}
