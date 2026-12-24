use crate::ids::BREAKER_OF_ARMIES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Breaker of Armies: All creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREAKER_OF_ARMIES,
        "Breaker of Armies",
        "{8}",
        &["Eldrazi"],
        10,
        8,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
}
