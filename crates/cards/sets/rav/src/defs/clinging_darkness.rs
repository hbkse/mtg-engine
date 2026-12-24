use crate::ids::CLINGING_DARKNESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Clinging Darkness: Enchant creature
// Enchanted creature gets -4/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLINGING_DARKNESS,
        "Clinging Darkness",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -4, -1))
}
