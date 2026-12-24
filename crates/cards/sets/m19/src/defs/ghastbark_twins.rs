use crate::ids::GHASTBARK_TWINS;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ghastbark Twins: Trample. This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHASTBARK_TWINS,
        "Ghastbark Twins",
        "{5}{G}{G}",
        &["Treefolk"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
