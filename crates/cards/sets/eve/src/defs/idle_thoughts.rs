use crate::helpers::*;
use crate::ids::IDLE_THOUGHTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Idle Thoughts: {2}: Draw a card if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IDLE_THOUGHTS, "Idle Thoughts", "{3}{U}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            // Checked as the ability resolves.
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You)),
                    n: 1,
                })),
                Effect::draw(1),
            ),
        )
        .with_text("{2}: Draw a card if you have no cards in hand."),
    )
}
