use crate::ids::AERITH_GAINSBOROUGH;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Aerith Gainsborough: Lifelink
// Whenever you gain life, put a +1/+1 counter on Aerith Gainsborough.
// When Aerith Gainsborough dies, put X +1/+1 counters on each legendary creature you control, where X is the number of +1/+1 counters on Aerith Gainsborough.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERITH_GAINSBOROUGH,
        "Aerith Gainsborough",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Aerith Gainsborough."),
    )
    .with_ability(
        // Rule 603.10a: the counters it had as it last existed.
        Ability::when_dies(Effect::PutCounters {
            on: Objects::Matching(
                ObjectFilter::creature()
                    .supertype(Supertype::Legendary)
                    .you_control(),
            ),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
        })
        .with_text("When Aerith Gainsborough dies, put X +1/+1 counters on each legendary creature you control, where X is the number of +1/+1 counters on Aerith Gainsborough."),
    )
}
