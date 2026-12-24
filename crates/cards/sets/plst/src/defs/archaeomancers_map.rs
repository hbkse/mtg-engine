use crate::helpers::*;
use crate::ids::ARCHAEOMANCERS_MAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Archaeomancer's Map: When this artifact enters, search your library for up to two basic Plains cards, reveal them, put them into your hand, then shuffle.
// Whenever a land an opponent controls enters, if that player controls more lands than you, you may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::artifact(ARCHAEOMANCERS_MAP, "Archaeomancer's Map", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                2,
                CardDestination::Hand,
            ))
            .with_text("When this artifact enters, search your library for up to two basic Plains cards, reveal them, put them into your hand, then shuffle."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if" clause; in a two-player game
            // "that player" is your only opponent.
            Ability::triggered_if(
                Trigger::enters(lands().opponent_controls()),
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(lands().controlled_by_that_player())),
                            Box::new(count(lands().you_control())),
                        ),
                        n: 1,
                    }),
                },
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Whenever a land an opponent controls enters, if that player controls more lands than you, you may put a land card from your hand onto the battlefield."),
        )
}
