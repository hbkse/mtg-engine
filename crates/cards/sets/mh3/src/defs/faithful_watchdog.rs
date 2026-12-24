use crate::ids::FAITHFUL_WATCHDOG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Faithful Watchdog: Vigilance
// This creature enters with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAITHFUL_WATCHDOG,
        "Faithful Watchdog",
        "{G}{W}",
        &["Dog"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
}
