use crate::helpers::*;
use crate::ids::NYKTHOS_PARAGON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Nykthos Paragon: Whenever you gain life, you may put that many +1/+1 counters on each creature you control. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYKTHOS_PARAGON,
        "Nykthos Paragon",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        4,
        6,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        // Rule 603.2h: once the counters are put this turn, it doesn't
        // trigger again; declining leaves it free to.
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::EventAmount,
                    },
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you gain life, you may put that many +1/+1 counters on each creature you control. Do this only once each turn."),
    )
}
