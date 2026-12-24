use crate::helpers::*;
use crate::ids::PRIEST_OF_THE_CROSSING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Priest of the Crossing: Flying
// At the beginning of each end step, put X +1/+1 counters on each creature you control, where X is the number of creatures that died under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_THE_CROSSING,
        "Priest of the Crossing",
        "{3}{W}",
        &["Zombie", "Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                // Rule 700.4: each creature is judged as it last existed.
                count: Amount::count_this_turn(EventFilter::dies(
                    ObjectFilter::creature().you_control(),
                )),
            },
        )
        .with_text("At the beginning of each end step, put X +1/+1 counters on each creature you control, where X is the number of creatures that died under your control this turn."),
    )
}
