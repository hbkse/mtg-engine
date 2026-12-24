use crate::ids::HARBINGER_OF_NIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Harbinger of Night: At the beginning of your upkeep, put a -1/-1 counter on each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBINGER_OF_NIGHT,
        "Harbinger of Night",
        "{2}{B}{B}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature()),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, put a -1/-1 counter on each creature."),
    )
}
