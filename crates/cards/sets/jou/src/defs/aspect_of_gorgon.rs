use crate::ids::ASPECT_OF_GORGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aspect of Gorgon: Enchant creature
// Enchanted creature gets +1/+3 and has deathtouch. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASPECT_OF_GORGON,
        "Aspect of Gorgon",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Deathtouch,
    ))
}
