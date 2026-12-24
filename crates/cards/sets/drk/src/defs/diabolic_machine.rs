use crate::helpers::*;
use crate::ids::DIABOLIC_MACHINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};

// Diabolic Machine: {3}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIABOLIC_MACHINE,
        "Diabolic Machine",
        "{7}",
        &["Construct"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{3}: Regenerate this creature."),
    )
}
