use crate::helpers::*;
use crate::ids::FOE_RAZER_REGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::object::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Foe-Razer Regent: Flying
// When this creature enters, you may have it fight target creature you don't control.
// Whenever a creature you control fights, put two +1/+1 counters on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOE_RAZER_REGENT, "Foe-Razer Regent", "{5}{G}{G}", &["Dragon"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creatures())],
                Effect::Optional {
                    effect: Box::new(Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    }),
                },
            )
            .with_text("When this creature enters, you may have it fight target creature you don't control."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 701.14a.
                Trigger::On(
                    EventFilter::new(EventKind::Fought)
                        .object(ObjectFilter::creature().you_control()),
                ),
                vec![],
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutCounters {
                        on: Objects::Triggering,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                ),
            )
            .with_text("Whenever a creature you control fights, put two +1/+1 counters on it at the beginning of the next end step."),
        )
}
