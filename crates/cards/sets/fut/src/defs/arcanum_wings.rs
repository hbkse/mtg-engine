use crate::ids::ARCANUM_WINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Arcanum Wings: Enchant creature
// Enchanted creature has flying.
// Aura swap {2}{U} ({2}{U}: Exchange this Aura with an Aura card in your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARCANUM_WINGS,
        "Arcanum Wings",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::aura_swap("{2}{U}"))
}
