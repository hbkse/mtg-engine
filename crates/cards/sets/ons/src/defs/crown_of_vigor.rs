use crate::helpers::*;
use crate::ids::CROWN_OF_VIGOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crown of Vigor: Enchant creature
// Enchanted creature gets +1/+1.
// Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_VIGOR,
        "Crown of Vigor",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(crown(
        |them| Effect::pump(them, 1, 1),
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +1/+1 until end of turn.",
    ))
}
