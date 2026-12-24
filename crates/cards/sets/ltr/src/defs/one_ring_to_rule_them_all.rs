use crate::helpers::*;
use crate::ids::ONE_RING_TO_RULE_THEM_ALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// One Ring to Rule Them All: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — The Ring tempts you, then each player mills cards equal to your Ring-bearer's power.
// II — Destroy all nonlegendary creatures.
// III — Each opponent loses 1 life for each creature card in that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        ONE_RING_TO_RULE_THEM_ALL,
        "One Ring to Rule Them All",
        "{2}{B}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::ring_tempts_you(),
                // Rule 701.54b: at most one permanent is your Ring-bearer;
                // without one, no cards.
                Effect::Mill {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::your_ring_bearer()),
                        what: Aggregate::GreatestPower,
                    },
                },
            ]),
        )
        .with_text("I — The Ring tempts you, then each player mills cards equal to your Ring-bearer's power."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_supertype(Supertype::Legendary),
            )),
        )
        .with_text("II — Destroy all nonlegendary creatures."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .controlled_by_that_player(),
                    ),
                }),
            },
        )
        .with_text("III — Each opponent loses 1 life for each creature card in that player's graveyard."),
    )
}
