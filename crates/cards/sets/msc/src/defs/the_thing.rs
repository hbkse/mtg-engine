use crate::helpers::*;
use crate::ids::THE_THING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// The Thing: Trample
// At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put four +1/+1 counters on The Thing.
// Whenever The Thing attacks, you may pay {R}{G}{W}{U}. When you do, double the number of each kind of counter on any number of target permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_THING, "The Thing", "{5}{G}", &["Human", "Hero"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
                vec![],
                Effect::plus_one_counters_on_self(4),
            )
            .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put four +1/+1 counters on The Thing."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}{G}{W}{U}"),
                        life: 0,
                    },
                    // Rule 603.12: "when you do" is a reflexive trigger.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::permanent().you_control().any_number()],
                        effect: Box::new(Effect::DoubleCounters {
                            on: Objects::EachTarget,
                            counter: None,
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever The Thing attacks, you may pay {R}{G}{W}{U}. When you do, double the number of each kind of counter on any number of target permanents you control."),
        )
}
