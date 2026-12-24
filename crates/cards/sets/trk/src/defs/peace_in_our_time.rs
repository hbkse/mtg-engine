use crate::helpers::*;
use crate::ids::PEACE_IN_OUR_TIME;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Peace in Our Time: At the beginning of combat on each player's turn, that player may draw a card. If they do, they can't attack this turn and you put a peace counter on this enchantment.
// At the beginning of your upkeep, if this enchantment has twelve or more peace counters on it, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PEACE_IN_OUR_TIME, "Peace in Our Time", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ActivePlayer,
                    effect: Box::new(Effect::seq(vec![
                        // Rule 608.2d: the active player makes the choice.
                        Effect::ChosenBy {
                            chooser: PlayerRef::ThatPlayer,
                            effect: Box::new(Effect::Optional {
                                effect: Box::new(Effect::DrawCards {
                                    player: PlayerRef::ThatPlayer,
                                    count: Amount::Fixed(1),
                                }),
                            }),
                        },
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::new(EventKind::Drew)
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                            Effect::seq(vec![
                                // Rule 508.1c: "you" is the player who has
                                // the ability, so it restricts their creatures.
                                Effect::player_gets(
                                    PlayerRef::ThatPlayer,
                                    StaticAbility::Restriction {
                                        filter: ObjectFilter::creature().you_control(),
                                        restriction: Restriction::CantAttack,
                                    },
                                ),
                                put_counters(Objects::This, named("peace"), 1),
                            ]),
                        ),
                    ])),
                },
            )
            .with_text("At the beginning of combat on each player's turn, that player may draw a card. If they do, they can't attack this turn and you put a peace counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("peace")),
                    },
                    n: 12,
                },
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if this enchantment has twelve or more peace counters on it, you win the game."),
        )
}
