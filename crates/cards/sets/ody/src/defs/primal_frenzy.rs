use crate::helpers::*;
use crate::ids::PRIMAL_FRENZY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Primal Frenzy: Enchant creature
// Enchanted creature has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRIMAL_FRENZY,
        "Primal Frenzy",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(attached_has(Ability::Keyword(Keyword::Trample)))
}
