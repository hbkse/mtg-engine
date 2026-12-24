use crate::helpers::*;
use crate::ids::CHAINERS_TORMENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Chainer's Torment: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — This Saga deals 2 damage to each opponent and you gain 2 life.
// III — Create an X/X black Nightmare Horror creature token, where X is half your life total, rounded up. It deals X damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::saga(CHAINERS_TORMENT, "Chainer's Torment", "{3}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![damage_each_opponent(2), Effect::gain_life(2)]),
            )
            .with_text("I, II — This Saga deals 2 damage to each opponent and you gain 2 life."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    // Rule 107.3: X is fixed as the ability resolves.
                    Effect::SetX(Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                        round_up: true,
                    }),
                    Effect::sized_tokens(
                        token("dom", token_ids::NIGHTMARE_HORROR),
                        Amount::Fixed(1),
                        Amount::X,
                    ).named("created"),
                    Effect::DealDamage {
                        from: Objects::named("created"),
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::X,
                    },
                ]),
            )
            .with_text("III — Create an X/X black Nightmare Horror creature token, where X is half your life total, rounded up. It deals X damage to you."),
        )
}
