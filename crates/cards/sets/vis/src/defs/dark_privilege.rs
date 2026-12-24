use crate::helpers::*;
use crate::ids::DARK_PRIVILEGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dark Privilege: Enchant creature
// Enchanted creature gets +1/+1.
// Sacrifice a creature: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DARK_PRIVILEGE,
        "Dark Privilege",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("Sacrifice a creature: Regenerate enchanted creature."),
    )
}
