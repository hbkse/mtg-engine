use crate::ids::GITAXIAN_ANATOMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Gitaxian Anatomist: When this creature enters, you may tap it. If you do, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GITAXIAN_ANATOMIST,
        "Gitaxian Anatomist",
        "{3}{U}",
        &["Phyrexian", "Wizard"],
        2,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::This)),
            },
            // "If you do": it was tapped by this effect (rule 608.2c).
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Tapped)
                        .object(ObjectFilter::attached_self()),
                    window: Window::ThisResolution,
                },
                Effect::Proliferate,
            ),
        ]))
        .with_text("When this creature enters, you may tap it. If you do, proliferate."),
    )
}
