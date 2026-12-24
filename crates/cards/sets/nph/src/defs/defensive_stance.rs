use crate::ids::DEFENSIVE_STANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Defensive Stance: Enchant creature
// Enchanted creature gets -1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEFENSIVE_STANCE,
        "Defensive Stance",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -1, 1))
}
