use crate::helpers::*;
use crate::ids::VINCENT_VENGEFUL_ATONER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Vincent, Vengeful Atoner: Menace
// Whenever one or more creatures you control deal combat damage to a player, put a +1/+1 counter on Vincent.
// Chaos — Whenever Vincent deals combat damage to an opponent, it deals that much damage to each other opponent if Vincent's power is 7 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINCENT_VENGEFUL_ATONER,
        "Vincent, Vengeful Atoner",
        "{2}{R}",
        &["Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, put a +1/+1 counter on Vincent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            // Not an intervening "if" (603.4): its power is asked only as
            // the ability resolves (ruling).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                    n: 7,
                },
                // "Each other opponent": none with two players.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Not(Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::Triggering,
                        ))),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::EventAmount,
                        },
                    )),
                },
            ),
        )
        .with_text("Chaos — Whenever Vincent deals combat damage to an opponent, it deals that much damage to each other opponent if Vincent's power is 7 or greater."),
    )
}
