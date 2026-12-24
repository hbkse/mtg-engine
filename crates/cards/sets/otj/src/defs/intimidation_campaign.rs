use crate::helpers::*;
use crate::ids::INTIMIDATION_CAMPAIGN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Intimidation Campaign: When this enchantment enters, each opponent loses 1 life, you gain 1 life, and you draw a card.
// Whenever you commit a crime, you may return this enchantment to its owner's hand. (It returns only from the battlefield. Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTIMIDATION_CAMPAIGN, "Intimidation Campaign", "{1}{U}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![drain(1), Effect::draw(1)]))
                .with_text("When this enchantment enters, each opponent loses 1 life, you gain 1 life, and you draw a card."),
        )
        // Rule 700.13.
        .with_ability(
            Ability::triggered(
                Trigger::commits_crime(Who::You),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text("Whenever you commit a crime, you may return this enchantment to its owner's hand."),
        )
}
