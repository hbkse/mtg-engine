use crate::helpers::*;
use crate::ids::SCOUTING_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scouting Hawk: Flying
// Keen Sight — When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(SCOUTING_HAWK, "Scouting Hawk", "{2}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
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
                    ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("Keen Sight — When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle."),
        )
}
