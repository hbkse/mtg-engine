use crate::ids::INDESTRUCTIBILITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Indestructibility: Enchant permanent
// Enchanted permanent has indestructible. (Effects that say "destroy" don't destroy that permanent. A creature with indestructible can't be destroyed by damage.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INDESTRUCTIBILITY,
        "Indestructibility",
        "{3}{W}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Indestructible,
    ))
}
