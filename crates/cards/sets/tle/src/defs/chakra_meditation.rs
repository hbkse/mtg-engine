use crate::helpers::*;
use crate::ids::CHAKRA_MEDITATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chakra Meditation: When this enchantment enters, return up to one target instant or sorcery card from your graveyard to your hand.
// Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless there are three or more Lesson cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHAKRA_MEDITATION, "Chakra Meditation", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, return up to one target instant or sorcery card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(Condition::Not(Box::new(lessons(3))), discard(1)),
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless there are three or more Lesson cards in your graveyard."),
        )
}
