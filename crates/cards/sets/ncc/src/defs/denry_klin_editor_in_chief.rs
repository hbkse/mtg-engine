use crate::helpers::*;
use crate::ids::DENRY_KLIN_EDITOR_IN_CHIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Denry Klin, Editor in Chief: Denry Klin enters with your choice of a +1/+1, first strike, or vigilance counter on it.
// Whenever a nontoken creature you control enters, if Denry Klin has counters on it, put the same number of each kind of counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DENRY_KLIN_EDITOR_IN_CHIEF, "Denry Klin, Editor in Chief", "{2}{W}{U}", &["Cat", "Advisor"], 2, 2)
        .legendary()
        .with_ability(Ability::enters_with_counter_choice(
            vec![CounterKind::PlusOnePlusOne, named("first strike"), named("vigilance")],
            1,
        ))
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(creatures_you_control().token(false)),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_any_counter(),
                },
                vec![],
                Effect::PutItsCounters {
                    from: Objects::This,
                    on: Objects::Triggering,
                },
            )
            .with_text("Whenever a nontoken creature you control enters, if Denry Klin has counters on it, put the same number of each kind of counter on that creature."),
        )
}
