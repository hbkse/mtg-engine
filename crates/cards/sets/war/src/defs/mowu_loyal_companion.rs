use crate::ids::MOWU_LOYAL_COMPANION;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mowu, Loyal Companion: Vigilance, trample
// If one or more +1/+1 counters would be put on Mowu, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOWU_LOYAL_COMPANION,
        "Mowu, Loyal Companion",
        "{3}{G}",
        &["Dog"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            ObjectFilter::attached_self(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
}
