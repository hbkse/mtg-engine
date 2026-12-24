use crate::helpers::*;
use crate::ids::THE_INNER_LIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// The Inner Light: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Return target green or white creature card from your graveyard to the battlefield.
// II — Choose target creature. Whenever it deals combat damage to a player this turn, you draw that many cards.
// III — You gain life equal to the greatest power among creatures you control. Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_INNER_LIGHT, "The Inner Light", "{3}{G}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard()
                        .color(Color::Green)
                        .color(Color::White),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("I — Return target green or white creature card from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature()],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ))),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                ),
            )
            .with_text("II — Choose target creature. Whenever it deals combat damage to a player this turn, you draw that many cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::GreatestPower,
                        },
                    },
                    Effect::create_tokens(token("trk", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("III — You gain life equal to the greatest power among creatures you control. Create a Treasure token."),
        )
}
