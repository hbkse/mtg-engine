use crate::helpers::*;
use crate::ids::RELIC_RETRIEVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Relic Retriever: First strike
// At the beginning of each end step, if a card left your graveyard this turn, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIC_RETRIEVER,
        "Relic Retriever",
        "{1}{R}",
        &["Spirit", "Monkey"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            card_left_your_graveyard_this_turn(),
            vec![],
            Effect::create_tokens(token("soc", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of each end step, if a card left your graveyard this turn, create a Treasure token."),
    )
}
