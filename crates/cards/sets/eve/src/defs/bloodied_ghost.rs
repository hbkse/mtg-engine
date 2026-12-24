use crate::ids::BLOODIED_GHOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bloodied Ghost: Flying
// This creature enters with a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODIED_GHOST,
        "Bloodied Ghost",
        "{1}{W/B}{W/B}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
