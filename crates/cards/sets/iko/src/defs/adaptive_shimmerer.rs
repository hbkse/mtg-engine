use crate::ids::ADAPTIVE_SHIMMERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Adaptive Shimmerer: Flash
// This creature enters with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADAPTIVE_SHIMMERER,
        "Adaptive Shimmerer",
        "{5}",
        &["Insect"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
}
