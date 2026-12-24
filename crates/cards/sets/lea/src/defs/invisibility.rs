use crate::ids::INVISIBILITY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Invisibility: Enchant creature
// Enchanted creature can't be blocked except by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INVISIBILITY,
        "Invisibility",
        "{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        // Rule 509.1b: a restriction on which creatures may block it.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall")),
    }))
}
