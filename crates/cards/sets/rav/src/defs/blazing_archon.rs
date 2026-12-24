use crate::ids::BLAZING_ARCHON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blazing Archon: Flying
// Creatures can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_ARCHON,
        "Blazing Archon",
        "{6}{W}{W}{W}",
        &["Archon"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature(),
        restriction: Restriction::cant_attack_player(Who::You),
    }))
}
