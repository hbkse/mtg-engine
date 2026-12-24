use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 2/2 blue Illusion creature token with "When this creature becomes the
/// target of a spell, sacrifice it."
pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 2, 2).with_ability(
        Ability::triggered(
            // Rule 115.1: a spell, not an ability, targeted it.
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature becomes the target of a spell, sacrifice it."),
    )
}
