use crate::ids::CRYPTBORN_HORROR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cryptborn Horror: Trample
// This creature enters with X +1/+1 counters on it, where X is the total life lost by your opponents this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTBORN_HORROR,
        "Cryptborn Horror",
        "{1}{B/R}{B/R}",
        &["Horror"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::SumEvents {
            event: EventFilter::life_lost(Who::Opponent),
            window: Window::ThisTurn,
        },
        condition: None,
    }))
}
