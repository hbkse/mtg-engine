use crate::helpers::*;
use crate::ids::TEMPLE_THIEF;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Temple Thief: This creature can't be blocked by enchanted creatures or enchantment creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPLE_THIEF,
        "Temple Thief",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(enchanted_or_enchantment_creature()),
    }))
}
