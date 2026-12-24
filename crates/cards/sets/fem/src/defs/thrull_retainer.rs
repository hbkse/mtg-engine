use crate::ids::THRULL_RETAINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thrull Retainer: Enchant creature
// Enchanted creature gets +1/+1.
// Sacrifice this Aura: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        THRULL_RETAINER,
        "Thrull Retainer",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("Sacrifice this Aura: Regenerate enchanted creature."),
    )
}
