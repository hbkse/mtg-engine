use crate::ids::NECROPOLIS_REGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Necropolis Regent: Flying
// Whenever a creature you control deals combat damage to a player, put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROPOLIS_REGENT, "Necropolis Regent", "{3}{B}{B}{B}", &["Vampire"], 6, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature().you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever a creature you control deals combat damage to a player, put that many +1/+1 counters on it."),
        )
}
