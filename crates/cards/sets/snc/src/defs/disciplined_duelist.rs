use crate::ids::DISCIPLINED_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Disciplined Duelist: Double strike
// This creature enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLINED_DUELIST,
        "Disciplined Duelist",
        "{G}{W}{U}",
        &["Human", "Citizen"],
        2,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
}
