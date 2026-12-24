use crate::ids::GOLGARI_DECOY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Golgari Decoy: All creatures able to block this creature do so.
// Scavenge {3}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_DECOY,
        "Golgari Decoy",
        "{3}{G}",
        &["Elf", "Rogue"],
        2,
        2,
    )
    // Rule 509.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
    .with_ability(Ability::scavenge("{3}{G}{G}"))
}
