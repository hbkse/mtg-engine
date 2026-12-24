use crate::ids::STORMCHASER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Stormchaser Drake: Flying
// Whenever this creature becomes the target of a spell you control, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCHASER_DRAKE,
        "Stormchaser Drake",
        "{1}{U}",
        &["Drake"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::You)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever this creature becomes the target of a spell you control, draw a card.",
        ),
    )
}
