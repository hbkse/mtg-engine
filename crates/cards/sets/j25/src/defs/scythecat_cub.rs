use crate::helpers::*;
use crate::ids::SCYTHECAT_CUB;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Scythecat Cub: Trample
// Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control. If this is the second time this ability has resolved this turn, double the number of +1/+1 counters on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCYTHECAT_CUB, "Scythecat Cub", "{1}{G}", &["Cat"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::if_else(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::DoubleCounters {
                        on: Objects::Target(0),
                        counter: Some(CounterKind::PlusOnePlusOne),
                    },
                    plus_counter(0),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control. If this is the second time this ability has resolved this turn, double the number of +1/+1 counters on that creature instead."),
        )
}
