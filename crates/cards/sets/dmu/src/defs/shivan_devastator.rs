use crate::ids::SHIVAN_DEVASTATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shivan Devastator: Flying, haste
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_DEVASTATOR,
        "Shivan Devastator",
        "{X}{R}",
        &["Dragon", "Hydra"],
        0,
        0,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
