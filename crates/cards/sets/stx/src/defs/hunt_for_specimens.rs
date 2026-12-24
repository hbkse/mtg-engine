use crate::helpers::*;
use crate::ids::HUNT_FOR_SPECIMENS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hunt for Specimens: Create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNT_FOR_SPECIMENS, "Hunt for Specimens", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(
                token(
                    "stx",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                1,
            ),
            Effect::learn(),
        ]),
    )
}
