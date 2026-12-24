use crate::helpers::*;
use crate::ids::MAZES_END;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Maze's End: This land enters tapped. {T}: Add {C}. {3}, {T}, Return this land to its owner's hand: Search your library for a Gate card, put it onto the battlefield, then shuffle. If you control ten or more Gates with different names, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::land(MAZES_END, "Maze's End")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::ReturnThisToHand],
            vec![],
            Effect::seq(vec![
                Effect::search_library(ObjectFilter::card_in_library().subtype("Gate"), 1, CardDestination::Battlefield),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().subtype("Gate").you_control(),
                            ),
                            what: Aggregate::DistinctNames,
                        },
                        n: 10,
                    },
                    Effect::win_the_game(),
                ),
            ]),
        ).with_text("{3}, {T}, Return this land to its owner's hand: Search your library for a Gate card, put it onto the battlefield, then shuffle. If you control ten or more Gates with different names, you win the game."))
}
