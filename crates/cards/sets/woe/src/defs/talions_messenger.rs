use crate::helpers::*;
use crate::ids::TALIONS_MESSENGER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Talion's Messenger: Flying
// Whenever you attack with one or more Faeries, draw a card, then discard a card. When you discard a card this way, put a +1/+1 counter on target Faerie you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALIONS_MESSENGER,
        "Talion's Messenger",
        "{2}{U}",
        &["Faerie", "Noble"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Faerie"), 1),
            vec![],
            Effect::seq(vec![
                loot(),
                // Rule 603.12: "when you discard a card this way".
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::discarded(Who::You),
                        window: Window::ThisResolution,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::permanent().subtype("Faerie").you_control(),
                        )],
                        effect: Box::new(plus_one(Objects::Target(0), 1)),
                    },
                ),
            ]),
        )
        .with_text("Whenever you attack with one or more Faeries, draw a card, then discard a card. When you discard a card this way, put a +1/+1 counter on target Faerie you control."),
    )
}
