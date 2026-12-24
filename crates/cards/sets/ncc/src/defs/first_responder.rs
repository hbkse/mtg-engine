use crate::helpers::*;
use crate::ids::FIRST_RESPONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// First Responder: Vigilance
// At the beginning of your end step, you may return another creature you control to its owner's hand, then put a number of +1/+1 counters equal to that creature's power on this creature.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(FIRST_RESPONDER, "First Responder", "{3}{G}", &["Ogre", "Citizen"], 3, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(others()),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(PlayerRef::Controller, others(), 1)
                                .named("chosen"),
                            Effect::ReturnToHand(Objects::named("chosen")),
                            // Rule 608.2h: its power as it last existed.
                            Effect::PutCounters {
                                on: Objects::This,
                                counter: CounterKind::PlusOnePlusOne,
                                count: Amount::Quantity {
                                    of: Objects::named("chosen"),
                                    what: Quantity::Power,
                                },
                            },
                        ])),
                    },
                ),
            )
            .with_text("At the beginning of your end step, you may return another creature you control to its owner's hand, then put a number of +1/+1 counters equal to that creature's power on this creature."),
        )
}
