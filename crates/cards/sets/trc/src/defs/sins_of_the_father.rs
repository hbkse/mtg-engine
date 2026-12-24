use crate::helpers::*;
use crate::ids::SINS_OF_THE_FATHER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sins of the Father: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each opponent sacrifices a nontoken creature of their choice.
// II — For each opponent, you create a 2/1 red Klingon Warrior creature token with haste.
// III — Exile target player's graveyard. Each opponent loses life equal to the number of creature cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SINS_OF_THE_FATHER, "Sins of the Father", "{3}{B}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().token(false),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("I — Each opponent sacrifices a nontoken creature of their choice."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("trc", token_ids::KLINGON_WARRIOR),
                    Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::All(vec![])),
                    },
                ),
            )
            .with_text("II — For each opponent, you create a 2/1 red Klingon Warrior creature token with haste."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    ))
                    .named("exiled"),
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: count(
                            ObjectFilter::card_in_exile()
                                .with_type(CardType::Creature)
                                .among(Objects::named("exiled")),
                        ),
                    },
                ]),
            )
            .with_text("III — Exile target player's graveyard. Each opponent loses life equal to the number of creature cards exiled this way."),
        )
}
