use crate::helpers::*;
use crate::ids::DARKNESS_DESCENDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Darkness Descends: Put two -1/-1 counters on each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARKNESS_DESCENDS, "Darkness Descends", "{2}{B}{B}").spell(
        vec![],
        put_counters(
            Objects::Matching(ObjectFilter::creature()),
            CounterKind::MinusOneMinusOne,
            2,
        ),
    )
}
