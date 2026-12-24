use crate::helpers::*;
use crate::ids::ENDLESS_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Endless Swarm: Create a 1/1 green Snake creature token for each card in your hand.
// Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps, copy this spell except for its epic ability.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENDLESS_SWARM, "Endless Swarm", "{5}{G}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("sok", token_ids::SNAKE_1_1_GREEN),
                count(ObjectFilter::card_in_hand().you_control()),
            ),
        )
        .with_keywords(&[Keyword::Epic])
}
