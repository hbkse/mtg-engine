use crate::helpers::*;
use crate::ids::TIDUS_YUNAS_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Tidus, Yuna's Guardian: At the beginning of combat on your turn, you may move a counter from target creature you control onto a second target creature you control.
// Cheer — Whenever one or more creatures you control with counters on them deal combat damage to a player, you may draw a card and proliferate. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIDUS_YUNAS_GUARDIAN, "Tidus, Yuna's Guardian", "{G}{W}{U}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(creatures_you_control().other_than_target(0)).separate_word(),
                ],
                // Rules 122.5 / 608.2d: a counter of any kind, chosen as it
                // resolves.
                Effect::Optional {
                    effect: Box::new(Effect::MoveCounters {
                        from: Objects::Target(0),
                        to: Objects::Target(1),
                        counter: None,
                        count: Some(Amount::Fixed(1)),
                    }),
                },
            )
            .with_text("At the beginning of combat on your turn, you may move a counter from target creature you control onto a second target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control().with_any_counter()),
                ),
                vec![],
                // Rule 603.2h: used up for the turn only if it's done.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::draw(1),
                        Effect::Proliferate,
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Cheer — Whenever one or more creatures you control with counters on them deal combat damage to a player, you may draw a card and proliferate. Do this only once each turn."),
        )
}
