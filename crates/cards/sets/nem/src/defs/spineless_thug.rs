use crate::ids::SPINELESS_THUG;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spineless Thug: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINELESS_THUG,
        "Spineless Thug",
        "{1}{B}",
        &["Phyrexian", "Zombie", "Mercenary"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
