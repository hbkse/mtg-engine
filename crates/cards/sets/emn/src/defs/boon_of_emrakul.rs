use crate::ids::BOON_OF_EMRAKUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Boon of Emrakul: Enchant creature
// Enchanted creature gets +3/-3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BOON_OF_EMRAKUL,
        "Boon of Emrakul",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, -3))
}
