use crate::helpers::{creatures_you_control, lose, put_counters, token};
use crate::ids::LOLTH_SPIDER_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;

// Lolth, Spider Queen: Whenever a creature you control dies, put a loyalty counter on Lolth.
// 0: You draw a card and you lose 1 life.
// −3: Create two 2/1 black Spider creature tokens with reach and menace.
// −8: You get an emblem with "Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(LOLTH_SPIDER_QUEEN, "Lolth, Spider Queen", "{3}{B}{B}", "Lolth", 4).legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                put_counters(Objects::This, CounterKind::Loyalty, 1),
            )
            .with_text("Whenever a creature you control dies, put a loyalty counter on Lolth."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("0: You draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::create_tokens(token("afr", token_ids::SPIDER_2_1_BLACK), 2),
            )
            .with_text("−3: Create two 2/1 black Spider creature tokens with reach and menace."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered_if(
                        Trigger::On(
                            EventFilter::new(EventKind::RecipientDealtDamage)
                                .by(Who::Opponent)
                                .source(creatures_you_control())
                                .with(EventPredicate::Combat(true)),
                        ),
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::SumEvents {
                                event: EventFilter::life_lost(Who::Opponent),
                                window: Window::ThisTurn,
                            },
                            n: 8,
                        })),
                        vec![],
                        Effect::LoseLife {
                            player: PlayerRef::Triggering,
                            amount: Amount::Minus(
                                Box::new(Amount::Fixed(8)),
                                Box::new(Amount::SumEvents {
                                    event: EventFilter::life_lost(Who::Opponent),
                                    window: Window::ThisTurn,
                                }),
                            ),
                        },
                    )
                    .with_text("Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference.")],
                },
            )
            .with_text("−8: You get an emblem with \"Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference.\""),
        )
}
