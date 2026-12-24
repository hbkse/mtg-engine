use crate::helpers::*;
use crate::ids::FELOTHAR_DAWN_OF_THE_ABZAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Felothar, Dawn of the Abzan: Trample
// Whenever Felothar enters or attacks, you may sacrifice a nonland permanent. When you do, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELOTHAR_DAWN_OF_THE_ABZAN,
        "Felothar, Dawn of the Abzan",
        "{W}{B}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: nonland_permanent().you_control(),
                },
                // Rule 603.12: a reflexive trigger.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Felothar enters or attacks, you may sacrifice a nonland permanent. When you do, put a +1/+1 counter on each creature you control."),
    )
}
