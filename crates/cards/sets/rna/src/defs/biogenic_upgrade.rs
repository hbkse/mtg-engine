use crate::ids::BIOGENIC_UPGRADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Biogenic Upgrade: Distribute three +1/+1 counters among one, two, or three target creatures, then double the number of +1/+1 counters on each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BIOGENIC_UPGRADE, "Biogenic Upgrade", "{4}{G}{G}").spell(
        vec![TargetSpec::creature().divided_among_at_most(3, 3)],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
            Effect::DoubleCounters {
                on: Objects::EachTarget,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        ]),
    )
}
