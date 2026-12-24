use crate::helpers::*;
use crate::ids::TESTER_OF_THE_TANGENTIAL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Tester of the Tangential: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// At the beginning of combat on your turn, you may pay {X}. When you do, move X +1/+1 counters from this creature onto another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TESTER_OF_THE_TANGENTIAL, "Tester of the Tangential", "{1}{U}", &["Djinn", "Wizard"], 1, 1)
        .with_ability(Ability::increment())
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().other()],
                        effect: Box::new(Effect::MoveCounters {
                            from: Objects::This,
                            to: Objects::Target(0),
                            counter: Some(CounterKind::PlusOnePlusOne),
                            count: Some(Amount::X),
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of combat on your turn, you may pay {X}. When you do, move X +1/+1 counters from this creature onto another target creature."),
        )
}
