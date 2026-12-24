use crate::helpers::*;
use crate::ids::CROWN_OF_SUSPICION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crown of Suspicion: Enchant creature
// Enchanted creature gets +2/-1.
// Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +2/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_SUSPICION,
        "Crown of Suspicion",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -1))
    .with_ability(crown(
        |them| Effect::pump(them, 2, -1),
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +2/-1 until end of turn.",
    ))
}
