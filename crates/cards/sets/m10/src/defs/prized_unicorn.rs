use crate::ids::PRIZED_UNICORN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Prized Unicorn: All creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIZED_UNICORN,
        "Prized Unicorn",
        "{3}{G}",
        &["Unicorn"],
        2,
        2,
    )
    // Rule 509.1c: a requirement for every creature able to block it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
}
