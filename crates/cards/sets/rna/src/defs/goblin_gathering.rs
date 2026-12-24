use crate::helpers::*;
use crate::ids::GOBLIN_GATHERING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Goblin Gathering: Create a number of 1/1 red Goblin creature tokens equal to two plus the number of cards named Goblin Gathering in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_GATHERING, "Goblin Gathering", "{2}{R}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("rna", token_ids::GOBLIN_1_1_RED),
            Amount::Plus(
                Box::new(count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .named("Goblin Gathering"),
                )),
                2,
            ),
        ),
    )
}
