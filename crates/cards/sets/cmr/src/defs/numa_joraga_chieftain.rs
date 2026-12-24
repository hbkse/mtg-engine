use crate::helpers::*;
use crate::ids::NUMA_JORAGA_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Numa, Joraga Chieftain: At the beginning of combat on your turn, you may pay {X}{X}. When you do, distribute X +1/+1 counters among any number of target Elves.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NUMA_JORAGA_CHIEFTAIN,
        "Numa, Joraga Chieftain",
        "{2}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}{X}"),
                    life: 0,
                },
                // Rules 603.12 / 603.3d: divided as the reflexive ability is
                // put on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(ObjectFilter::permanent().subtype("Elf")).divided_x(),
                    ],
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {X}{X}. When you do, distribute X +1/+1 counters among any number of target Elves."),
    )
}
