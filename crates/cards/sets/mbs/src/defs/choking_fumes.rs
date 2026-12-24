use crate::helpers::*;
use crate::ids::CHOKING_FUMES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Choking Fumes: Put a -1/-1 counter on each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHOKING_FUMES, "Choking Fumes", "{2}{W}").spell(
        vec![],
        put_counters(
            Objects::Matching(ObjectFilter::creature().attacking()),
            CounterKind::MinusOneMinusOne,
            1,
        ),
    )
}
