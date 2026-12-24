use crate::helpers::*;
use crate::ids::WOLFCALLERS_HOWL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wolfcaller's Howl: At the beginning of your upkeep, create X 2/2 green Wolf creature tokens, where X is the number of your opponents with four or more cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WOLFCALLERS_HOWL, "Wolfcaller's Howl", "{3}{G}").with_ability(
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c14", token_ids::WOLF_2_2_GREEN),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                    n: 4,
                }),
            },
        ),
    )
    .with_text("At the beginning of your upkeep, create X 2/2 green Wolf creature tokens, where X is the number of your opponents with four or more cards in hand."),
)
}
