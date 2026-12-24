use crate::helpers::*;
use crate::ids::SPACE_MARINE_SCOUT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Vigilance},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Space Marine Scout: First strike, vigilance
// Concealed Position — When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPACE_MARINE_SCOUT,
        "Space Marine Scout",
        "{2}{W}",
        &["Astartes", "Scout"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike, Vigilance])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            {
                let lands = ObjectFilter::permanent().with_type(CardType::Land);
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(lands.clone().controlled_by_that_player())),
                            Box::new(count(lands.you_control())),
                        ),
                        n: 1,
                    }),
                }
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            },
        )
        .with_text("Concealed Position — When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."),
    )
}
