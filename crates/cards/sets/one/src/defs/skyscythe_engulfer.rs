use crate::ids::SKYSCYTHE_ENGULFER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skyscythe Engulfer: Reach, trample
// This creature can't be blocked by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSCYTHE_ENGULFER,
        "Skyscythe Engulfer",
        "{5}{G}",
        &["Phyrexian", "Beast"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
