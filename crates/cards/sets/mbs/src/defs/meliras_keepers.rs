use crate::ids::MELIRAS_KEEPERS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Melira's Keepers: This creature can't have counters put on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELIRAS_KEEPERS,
        "Melira's Keepers",
        "{4}{G}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_have_counters(
        ObjectFilter::attached_self(),
        None,
    )))
}
