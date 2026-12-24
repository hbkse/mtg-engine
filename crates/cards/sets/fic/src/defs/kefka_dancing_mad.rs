use crate::helpers::*;
use crate::ids::KEFKA_DANCING_MAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kefka, Dancing Mad: During your turn, Kefka has indestructible.
// At the beginning of your end step, exile a card at random from each opponent's graveyard. You may cast any number of spells from among cards exiled this way without paying their mana costs. Then each player who owns a spell you cast this way loses life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEFKA_DANCING_MAD, "Kefka, Dancing Mad", "{5}{B}{R}", &["Human", "Wizard"], 6, 6)
        .legendary()
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(
                            Effect::ChooseAtRandom {
                                among: Objects::Matching(
                                    ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                                ),
                                filter: ObjectFilter::card_in_graveyard(),
                                count: 1,
                            }
                            .joining("chosen"),
                        ),
                    },
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // Rule 608.2g: cast one at a time while this resolves.
                    Effect::cast_any_number(
                        Objects::Matching(
                            ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                        ),
                        true,
                    ),
                    // One card per opponent was exiled, so each spell's
                    // owner is a different opponent: here, the opponent,
                    // for the one spell there can be.
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Aggregate {
                            over: Objects::CastThisWay,
                            what: Aggregate::TotalManaValue,
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your end step, exile a card at random from each opponent's graveyard. You may cast any number of spells from among cards exiled this way without paying their mana costs. Then each player who owns a spell you cast this way loses life equal to its mana value."),
        )
}
