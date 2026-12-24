use crate::helpers::*;
use crate::ids::LOYAL_WARHOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Loyal Warhound: Vigilance
// When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_WARHOUND, "Loyal Warhound", "{1}{W}", &["Dog"], 3, 1)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(ObjectFilter::permanent().with_type(CardType::Land).controlled_by_that_player())),
                    Box::new(count(ObjectFilter::permanent().with_type(CardType::Land).you_control())),
                ),
                n: 1,
            }),
        },
        vec![],
        Effect::search_library(ObjectFilter::basic_land_card_in_library().subtype("Plains"), 1, CardDestination::BattlefieldTapped),
    )
    .with_text("When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle."))
}
