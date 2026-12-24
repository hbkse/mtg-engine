use crate::ids::HEAVEN_SENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayUntil, PlayerRef};

// Heaven Sent: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Investigate.
// III — This Saga deals 1 damage to each opponent. Then if an opponent has 0 or less life, draw seven cards. Otherwise, exile this Saga and you may cast it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(HEAVEN_SENT, "Heaven Sent", "{U}{R}")
        .with_ability(
            Ability::chapter(&[1, 2], vec![], Effect::investigate())
                .with_text("I, II — Investigate."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(1),
                    },
                    // Rule 704.3: a player with 0 or less life loses only
                    // once this has resolved.
                    Effect::if_else(
                        Condition::ForAnyPlayer {
                            players: PlayerRef::EachOpponent,
                            condition: Box::new(Condition::Not(Box::new(
                                Condition::AmountAtLeast {
                                    amount: Amount::LifeOf(PlayerRef::ThatPlayer),
                                    n: 1,
                                },
                            ))),
                        },
                        Effect::draw(7),
                        Effect::seq(vec![
                            Effect::exile(Objects::This).named("exiled"),
                            Effect::MayPlay {
                                what: Objects::named("exiled"),
                                choose: None,
                                until: PlayUntil::EndOfTurn,
                                free: false,
                                cast_only: true,
                                terms: Default::default(),
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("III — This Saga deals 1 damage to each opponent. Then if an opponent has 0 or less life, draw seven cards. Otherwise, exile this Saga and you may cast it this turn."),
        )
}
