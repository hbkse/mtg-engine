use crate::ids::RUSTED_SLASHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rusted Slasher: Sacrifice an artifact: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSTED_SLASHER,
        "Rusted Slasher",
        "{4}",
        &["Phyrexian", "Horror"],
        4,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice an artifact: Regenerate this creature."),
    )
}
