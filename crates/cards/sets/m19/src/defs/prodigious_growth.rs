use crate::ids::PRODIGIOUS_GROWTH;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Prodigious Growth: Enchant creature
// Enchanted creature gets +7/+7 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRODIGIOUS_GROWTH,
        "Prodigious Growth",
        "{4}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 7, 7))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
