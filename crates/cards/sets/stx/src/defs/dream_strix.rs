use crate::ids::DREAM_STRIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Dream Strix: Flying
// When this creature becomes the target of a spell, sacrifice it.
// When this creature dies, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_STRIX,
        "Dream Strix",
        "{2}{U}",
        &["Bird", "Illusion"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell, sacrifice it."),
    )
    .with_ability(Ability::when_dies(Effect::learn()).with_text("When this creature dies, learn."))
}
