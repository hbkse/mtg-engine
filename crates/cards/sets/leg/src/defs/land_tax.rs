use crate::helpers::*;
use crate::ids::LAND_TAX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Land Tax: At the beginning of your upkeep, if an opponent controls more lands than you, you may search your library for up to three basic land cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(LAND_TAX, "Land Tax", "{W}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(search_basic_lands(3, CardDestination::Hand)),
            },
        )
        .with_text("At the beginning of your upkeep, if an opponent controls more lands than you, you may search your library for up to three basic land cards, reveal them, put them into your hand, then shuffle."),
    )
}
