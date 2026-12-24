use crate::helpers::*;
use crate::ids::ORIGIN_OF_THE_HIDDEN_ONES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Origin of the Hidden Ones: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga deals 4 damage to any target.
// II — Create two 1/1 black Assassin creature tokens with menace.
// III — Whenever an Assassin you control attacks this turn, create a 1/1 black Assassin creature token with menace that's tapped and attacking.
pub fn card() -> CardDefinition {
    let assassin = || token("acr", token_ids::ASSASSIN_1_1_BLACK_MENACE);
    CardDefinition::saga(
        ORIGIN_OF_THE_HIDDEN_ONES,
        "Origin of the Hidden Ones",
        "{3}{R}",
    )
    .with_ability(
        Ability::chapter(&[1], vec![TargetSpec::any_target()], Effect::damage(4, 0))
            .with_text("I — This Saga deals 4 damage to any target."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], Effect::create_tokens(assassin(), 2))
            .with_text("II — Create two 1/1 black Assassin creature tokens with menace."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                    ObjectFilter::permanent().subtype("Assassin").you_control(),
                ))),
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(assassin()),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }
                    .named("created"),
                    // Rule 508.4: it enters attacking, and never "attacked".
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            ),
        )
        .with_text("III — Whenever an Assassin you control attacks this turn, create a 1/1 black Assassin creature token with menace that's tapped and attacking."),
    )
}
