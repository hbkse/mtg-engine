use crate::helpers::*;
use crate::ids::SOUL_SNUFFERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Soul Snuffers: When this creature enters, put a -1/-1 counter on each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_SNUFFERS,
        "Soul Snuffers",
        "{2}{B}{B}",
        &["Elemental", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(put_counters(
            Objects::Matching(ObjectFilter::creature()),
            CounterKind::MinusOneMinusOne,
            1,
        ))
        .with_text("When this creature enters, put a -1/-1 counter on each creature."),
    )
}
