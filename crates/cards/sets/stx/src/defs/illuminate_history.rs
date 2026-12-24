use crate::helpers::*;
use crate::ids::ILLUMINATE_HISTORY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Illuminate History: Discard any number of cards, then draw that many cards. Then if there are seven or more cards in your graveyard, create a 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ILLUMINATE_HISTORY, "Illuminate History", "{2}{R}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: None,
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_graveyard().you_own()),
                        n: 7,
                    },
                    Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
                ),
            ]),
        )
}
