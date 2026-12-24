use crate::helpers::*;
use crate::ids::MADAME_NULL_POWER_BROKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Madame Null, Power Broker: Deathtouch
// Whenever another creature you control enters, you may pay life equal to its power. If you do, put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    // Its power as the cost is paid is "that many" too (rule 119.4).
    let power = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        MADAME_NULL_POWER_BROKER,
        "Madame Null, Power Broker",
        "{2}{B}",
        &["Demon", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life { amount: power() },
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: power(),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever another creature you control enters, you may pay life equal to its power. If you do, put that many +1/+1 counters on it."),
    )
}
