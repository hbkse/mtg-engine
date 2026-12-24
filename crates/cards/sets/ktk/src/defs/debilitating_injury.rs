use crate::ids::DEBILITATING_INJURY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Debilitating Injury: Enchant creature
// Enchanted creature gets -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEBILITATING_INJURY,
        "Debilitating Injury",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -2))
}
