use crate::ids::ELVISH_BARD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elvish Bard: All creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_BARD,
        "Elvish Bard",
        "{3}{G}{G}",
        &["Elf", "Shaman", "Bard"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1c: a requirement for every creature able to block it.
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
}
