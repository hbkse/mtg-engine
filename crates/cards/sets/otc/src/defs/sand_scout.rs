use crate::helpers::*;
use crate::ids::SAND_SCOUT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sand Scout: When this creature enters, if an opponent controls more lands than you, search your library for a Desert card, put it onto the battlefield tapped, then shuffle.
// Whenever one or more land cards are put into your graveyard from anywhere, create a 1/1 red, green, and white Sand Warrior creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(SAND_SCOUT, "Sand Scout", "{1}{W}", &["Human", "Scout"], 2, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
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
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Desert"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("When this creature enters, if an opponent controls more lands than you, search your library for a Desert card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            // "Land cards": a token isn't one (rule 111.6).
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .with_type(CardType::Land)
                                .token(false),
                        ),
                ),
                vec![],
                Effect::create_tokens(token("otc", token_ids::SAND_WARRIOR), 1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more land cards are put into your graveyard from anywhere, create a 1/1 red, green, and white Sand Warrior creature token. This ability triggers only once each turn."),
        )
}
