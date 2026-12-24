use crate::ids::CHANT_OF_THE_SKIFSANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chant of the Skifsang: Enchant creature
// Enchanted creature gets -13/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHANT_OF_THE_SKIFSANG,
        "Chant of the Skifsang",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -13, 0))
}
