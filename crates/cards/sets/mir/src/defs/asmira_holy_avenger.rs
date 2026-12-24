use crate::ids::ASMIRA_HOLY_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Asmira, Holy Avenger: Flying
// At the beginning of each end step, put a +1/+1 counter on Asmira for each creature put into your graveyard from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASMIRA_HOLY_AVENGER,
        "Asmira, Holy Avenger",
        "{2}{G}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::count_this_turn(EventFilter::dies(
                    ObjectFilter::creature().you_own(),
                )),
            },
        )
        .with_text("At the beginning of each end step, put a +1/+1 counter on Asmira for each creature put into your graveyard from the battlefield this turn."),
    )
}
