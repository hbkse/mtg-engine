use crate::ids::SPIRITUAL_FOCUS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Spiritual Focus: Whenever a spell or ability an opponent controls causes you to discard a card, you gain 2 life and you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRITUAL_FOCUS, "Spiritual Focus", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You)
                    .with(EventPredicate::CauseControlledBy(Who::Opponent)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            ]),
        )
        .with_text("Whenever a spell or ability an opponent controls causes you to discard a card, you gain 2 life and you may draw a card."),
    )
}
