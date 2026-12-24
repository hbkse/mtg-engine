use crate::ids::ASHENMOOR_GOUGER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ashenmoor Gouger: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHENMOOR_GOUGER,
        "Ashenmoor Gouger",
        "{B/R}{B/R}{B/R}",
        &["Elemental", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
