use crate::helpers::*;
use crate::ids::TRIAL_OF_KNOWLEDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trial of Knowledge: When this enchantment enters, draw three cards, then discard a card.
// When a Cartouche you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIAL_OF_KNOWLEDGE, "Trial of Knowledge", "{3}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![Effect::draw(3), discard(1)]),
            )
            .with_text("When this enchantment enters, draw three cards, then discard a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Cartouche").you_control()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text(
                "When a Cartouche you control enters, return this enchantment to its owner's hand.",
            ),
        )
}
